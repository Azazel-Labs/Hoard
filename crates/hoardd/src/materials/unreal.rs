//! What the pack's Unreal materials say of the texture sets they use. Hoard converts a `Material` or a
//! `MaterialInstanceConstant` to JSON (see `hoard_unreal::convert`), which has its blend mode and the textures it
//! samples: a set whose color map only masked materials use (leaves, grass) is cut out by that map's alpha, and one only
//! translucent materials use is see-through by it. What the material's inputs are fed (see [`hoard_unreal::graph`]) says
//! how it's lit: a roughness map made rougher, less shine than usual, a glow's color, the light coming through a leaf.
//!
//! Textures whose names don't make them a set (`WaterTexture`, `WaterTexture_Normal`) are one when a material is wired to
//! them, named after it. One found by name gets the maps its materials add to it.
//!
//! A material that mixes its color from several textures (layers, each where a mask says) draws with none of them alone: when
//! a model wears it, it's a set of its own, with maps painted for it (see [`super::paint`]).
//!
//! A model exported from Unreal names the materials in its slots, not their textures, so which set each material draws
//! with, and how, is worked out too (see [`Wear`]).

use std::cell::RefCell;
use std::collections::{BTreeMap, HashMap, HashSet};
use std::rc::Rc;

use anyhow::Result;
use hoard_core::MaterialLook;
use hoard_unreal::graph::{Expr, Function, Inputs, expand};
use rusqlite::Connection;
use serde_json::{Map, Value};
use tokio::runtime::Handle;

use super::Texture;
use super::names::{Found, Role, dir_of, material_name, resolution_label, stem_of, words};
use super::paint::{Coat, Paint};
use crate::AppState;

/// Where Unreal cuts a masked material out, unless it says otherwise.
const CLIP: f32 = 0.3333;
/// How much of a Two-Sided Foliage leaf's Subsurface Color shows. Unreal lets light through such a leaf only from behind
/// it, and in a thumbnail that's a dim sky; the renderer has light through glow evenly, so it's this much of its color:
/// Sunset's oak bush is as green as Unreal draws it, and a leaf left with Unreal's default of white isn't washed out.
const FOLIAGE_THROUGH: f32 = 0.25;
/// Instances of instances followed up to their base material.
const MAX_PARENTS: usize = 16;

/// The average linear color of textures (by index) a material lets light through by: its Subsurface Color's, where that's
/// a texture, as the renderer's light through is one color all over.
type Means = HashMap<usize, [f32; 3]>;

/// A converted material: the package it came from, and its JSON.
struct Material {
    /// The converted material's asset.
    id: String,
    package: String,
    json: Value,
    /// What a base material's inputs are fed, where that could be read.
    inputs: Option<Inputs>,
    /// The switches an instance sets.
    switches: BTreeMap<String, bool>,
}

/// The set of maps an Unreal material draws with, and how: what a model's slot holding that material wears.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Wear {
    /// The converted material's asset.
    pub(super) material: String,
    /// The set's path.
    pub(super) set: String,
    /// How this material draws the set, which can differ from how the set is drawn on its own: that's what all the
    /// materials using it agree on.
    pub(super) look: MaterialLook,
}

/// How a material ends up drawn, with what it takes from its parents.
#[derive(Debug, Clone, Default)]
struct Drawn {
    /// None when that's up to a parent the pack doesn't have.
    blend: Option<Blend>,
    clip: f32,
    two_sided: bool,
    /// Textures sampled, by parameter (or expression) name.
    textures: HashMap<String, String>,
    inputs: Option<Inputs>,
    shading: Shading,
    /// The numbers and colors instances set, by parameter name.
    scalars: HashMap<String, f32>,
    vectors: HashMap<String, [f32; 4]>,
    switches: HashMap<String, bool>,
}

/// What an input comes to: a texture (by index) times a color, or just the color.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Term {
    texture: Option<usize>,
    by: [f32; 4],
    /// The channel of the texture that's used, when it's one.
    channel: Option<usize>,
    /// How many times the texture repeats, across and down, where that's known.
    tiling: Option<[f32; 2]>,
}

/// The Unreal shading models drawn their own way.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
enum Shading {
    #[default]
    Lit,
    /// Light comes through it, by its Subsurface Color.
    Subsurface,
    /// Two-Sided Foliage: light comes through only from behind (see [`FOLIAGE_THROUGH`]).
    Foliage,
    /// Its color is its Emissive Color, and it has no shine.
    Unlit,
}

impl Shading {
    /// An `EMaterialShadingModel`, by name or by the byte older files have.
    fn parse(v: &Value) -> Self {
        match (v.as_str(), v.as_u64()) {
            (Some("MSM_Unlit"), _) | (_, Some(0)) => Self::Unlit,
            (Some("MSM_Subsurface"), _) | (_, Some(2)) => Self::Subsurface,
            (Some("MSM_TwoSidedFoliage"), _) | (_, Some(6)) => Self::Foliage,
            _ => Self::Lit,
        }
    }
}

impl Drawn {
    /// Light comes through it, by its Subsurface Color.
    fn subsurface(&self) -> bool {
        matches!(self.shading, Shading::Subsurface | Shading::Foliage)
    }

    fn foliage(&self) -> bool {
        self.shading == Shading::Foliage
    }

    /// An unlit material's inputs as a lit one's would be: Unreal draws its Emissive Color as it is, and grays out the rest
    /// but opacity. Its color is that, not also a glow, and it doesn't shine.
    fn unlit_inputs(&mut self) {
        let Some(inputs) = self.inputs.as_mut() else { return };
        let color = inputs.remove("EmissiveColor");
        inputs.retain(|k, _| k == "Opacity" || k == "OpacityMask");
        inputs.extend(color.map(|c| ("BaseColor".to_owned(), c)));
        inputs.insert("Roughness".to_owned(), Expr::Value([1.0; 4]));
        inputs.insert("Specular".to_owned(), Expr::Value([0.0; 4]));
    }

    /// Work an input out. `texture` finds the texture an object path names. None when it's more than a [`Term`].
    fn term(&self, e: &Expr, texture: &dyn Fn(&str) -> Option<usize>) -> Option<Term> {
        let plain = |by| Some(Term { texture: None, by, channel: None, tiling: None });
        match e {
            Expr::Value(v) => plain(*v),
            Expr::Scalar { name, value } => plain([self.scalars.get(name).copied().unwrap_or(*value); 4]),
            Expr::Vector { name, value } => plain(self.vectors.get(name).copied().unwrap_or(*value)),
            Expr::Texture { name, path, tiling } => {
                let path = name.as_ref().and_then(|n| self.textures.get(n)).unwrap_or(path);
                let tiling = match tiling {
                    Some(t) => self.term(t, texture).filter(|t| t.texture.is_none()).map(|t| [t.by[0], t.by[1]]),
                    None => Some([1.0; 2]),
                };
                Some(Term { texture: Some(texture(path)?), by: [1.0; 4], channel: None, tiling })
            }
            Expr::Channel(c, of) => {
                let t = self.term(of, texture)?;
                Some(Term { by: [*t.by.get(*c)?; 4], channel: t.texture.and(Some(*c)), ..t })
            }
            Expr::Multiply(a, b) => {
                let (a, b) = (self.term(a, texture)?, self.term(b, texture)?);
                if a.texture.is_some() && b.texture.is_some() {
                    return None;
                }
                let by = std::array::from_fn(|i| a.by[i] * b.by[i]);
                Some(Term { by, ..if a.texture.is_some() { a } else { b } })
            }
            Expr::Append(a, b) => {
                let (a, b) = (self.term(a, texture)?, self.term(b, texture)?);
                if a.texture.or(b.texture).is_some() {
                    return None;
                }
                plain([a.by[0], b.by[0], 1.0, 1.0])
            }
            Expr::Lerp(a, b, by) => {
                let by = self.term(by, texture).filter(|t| t.texture.is_none())?.by[0];
                if by <= 0.0 {
                    return self.term(a, texture);
                }
                if by >= 1.0 {
                    return self.term(b, texture);
                }
                let (a, b) = (self.term(a, texture)?, self.term(b, texture)?);
                if a.texture.or(b.texture).is_some() {
                    return None;
                }
                plain(std::array::from_fn(|i| a.by[i] + (b.by[i] - a.by[i]) * by))
            }
            Expr::Switch { .. } => self.term(self.switched(e), texture),
            // Those left are to functions the pack doesn't have.
            Expr::Call { .. } | Expr::Input { .. } | Expr::Other => None,
        }
    }

    /// The color of light coming through it: its Subsurface Color, and where that's a texture (a leaf's), the texture's
    /// average times what it's multiplied by. Unreal's default is white, but a Two-Sided Foliage leaf with nothing wired there
    /// shows none in Unreal's thumbnails (Synty's), so it has none. None when it lets none through or that isn't known.
    fn through(&self, texture: &dyn Fn(&str) -> Option<usize>, means: &Means) -> Option<[f32; 3]> {
        if !self.subsurface() {
            return None;
        }
        let by = match self.inputs.as_ref()?.get("SubsurfaceColor") {
            None if self.foliage() => return None,
            None => [1.0; 3],
            Some(e) => {
                let t = self.term(e, texture)?;
                let mean = match (t.texture, t.channel) {
                    (None, _) => [1.0; 3],
                    (Some(i), None) => *means.get(&i)?,
                    (Some(i), Some(c)) => [means.get(&i)?[c.min(2)]; 3],
                };
                std::array::from_fn(|i| mean[i] * t.by[i])
            }
        };
        let part = if self.foliage() { FOLIAGE_THROUGH } else { 1.0 };
        Some(by.map(|v| (v * part).max(0.0))).filter(|c| c.iter().any(|v| *v > 0.0))
    }

    /// The texture its Subsurface Color comes to, where light comes through it.
    fn through_maps(&self, texture: &dyn Fn(&str) -> Option<usize>) -> Option<usize> {
        let e = self.inputs.as_ref()?.get("SubsurfaceColor").filter(|_| self.subsurface())?;
        self.term(e, texture)?.texture
    }

    /// The side a switch is on, followed until it's something else.
    fn switched<'a>(&self, mut e: &'a Expr) -> &'a Expr {
        while let Expr::Switch { name, on, a, b } = e {
            e = if self.switches.get(name).copied().unwrap_or(*on) { a } else { b };
        }
        e
    }

    /// An input as it's painted. None when any of it isn't known.
    fn paint(&self, e: &Expr, texture: &dyn Fn(&str) -> Option<usize>) -> Option<Paint> {
        let of = |e: &Expr| self.paint(e, texture);
        Some(match self.switched(e) {
            Expr::Texture { name, path, tiling } => {
                let path = name.as_ref().and_then(|n| self.textures.get(n)).unwrap_or(path);
                let tiling = match tiling {
                    Some(t) => self.term(t, texture).filter(|t| t.texture.is_none()).map(|t| [t.by[0], t.by[1]]),
                    None => Some([1.0; 2]),
                };
                Paint::Texture { map: texture(path)?, tiling }
            }
            Expr::Channel(c, e) => Paint::channel((*c).min(3), of(e)?),
            Expr::Multiply(a, b) => Paint::multiply(of(a)?, of(b)?),
            Expr::Lerp(a, b, by) => match of(by)? {
                Paint::Value([by, ..]) if by <= 0.0 => of(a)?,
                Paint::Value([by, ..]) if by >= 1.0 => of(b)?,
                by => Paint::lerp(of(a)?, of(b)?, by),
            },
            e => Paint::Value(self.term(e, texture).filter(|t| t.texture.is_none())?.by),
        })
    }

    /// What to paint for a material whose color is known but isn't one texture's, and how to draw it. Only for one that's
    /// solid or cut out.
    fn coat(&self, texture: &dyn Fn(&str) -> Option<usize>, means: &Means) -> Option<(Coat, MaterialLook)> {
        let inputs = self.inputs.as_ref()?;
        let masked = match self.blend? {
            Blend::Masked => true,
            Blend::Other => false,
            Blend::Translucent => return None,
        };
        let input = |name: &str| inputs.get(name).and_then(|e| self.paint(e, texture));
        let or = |name: &str, or: f32| input(name).unwrap_or(Paint::Value([or; 4]));
        let opacity = input("OpacityMask").filter(|o| masked && !matches!(o, Paint::Value(_)));
        let mut look = MaterialLook::default();
        if opacity.is_some() {
            look.alpha_mode = Some("mask".to_owned());
            look.alpha_cutoff = Some(self.clip);
            look.double_sided = self.two_sided.then_some(true);
        }
        if let Some(Paint::Value([s, ..])) = input("Specular") {
            look.specular = Some(s.clamp(0.0, 1.0)).filter(|s| (s - 0.5).abs() > 1e-4);
        }
        if let Some(Paint::Value([r, g, b, _])) = input("EmissiveColor") {
            look.emissive = Some([r, g, b].map(|v| v.max(0.0))).filter(|e| e.iter().any(|v| *v > 0.0));
        }
        // Light through it, as for a set (see `numbers`): a champagne bottle's glass glows with the wine's color.
        look.subsurface = self.through(texture, means);
        if look.subsurface.is_some() && self.foliage() {
            look.subsurface_opacity = Some(0.0);
        } else if let (Some(_), Some(Paint::Value([o, ..]))) = (look.subsurface, input("Opacity")) {
            look.subsurface_opacity = Some(o.clamp(0.0, 1.0));
        }
        let coat = Coat {
            color: input("BaseColor")?,
            opacity,
            // Only a map's: Unreal's occlusion dims only light from the sky, so one number all over (Synty's
            // `AmbientOcculusion` is 0) leaves it as bright as ever, where ours would dim all of the room's light.
            occlusion: input("AmbientOcclusion")
                .filter(|o| !matches!(o, Paint::Value(_)))
                .unwrap_or(Paint::Value([1.0; 4])),
            roughness: or("Roughness", 0.5),
            metallic: or("Metallic", 0.0),
            glow: None,
        };
        coat.needed().then_some((coat, look))
    }

    /// The textures its inputs are wired to, its color map first: those used as they are and tiled as the color map is. None
    /// without a color map.
    fn maps(&self, textures: &[Texture], texture: &dyn Fn(&str) -> Option<usize>) -> Vec<(usize, Role)> {
        const INPUTS: [(&str, Role); 6] = [
            ("BaseColor", Role::BaseColor),
            ("Normal", Role::Normal),
            ("Roughness", Role::Roughness),
            ("Metallic", Role::Metalness),
            ("EmissiveColor", Role::Emissive),
            ("OpacityMask", Role::Opacity),
        ];
        let term = |name: &str| self.inputs.as_ref()?.get(name).and_then(|e| self.term(e, texture));
        let mut maps: Vec<(usize, Role)> = Vec::new();
        let Some(color) = term("BaseColor") else { return maps };
        for (name, role) in INPUTS {
            // What cuts a masked one out (the ivy's leaves, by a map of their own): Unreal reads the mask of no other.
            if role == Role::Opacity && self.blend != Some(Blend::Masked) {
                continue;
            }
            // A single number is read from a map's red here.
            let t = term(name).filter(|t| t.tiling == color.tiling && t.channel.is_none_or(|c| c == 0));
            match t.and_then(|t| t.texture).filter(|t| maps.iter().all(|(i, _)| i != t)) {
                Some(t) if role == Role::Normal => maps.push((t, textures[t].unreal_normal.unwrap_or(Role::NormalDx))),
                Some(t) => maps.push((t, role)),
                None if role == Role::BaseColor => break,
                None => {}
            }
        }
        maps
    }

    /// How its numbers say to draw a set of maps. `map` is the set's texture for a role. None when its wiring isn't known.
    fn numbers(
        &self,
        map: &dyn Fn(Role) -> Option<usize>,
        texture: &dyn Fn(&str) -> Option<usize>,
        means: &Means,
    ) -> Option<Numbers> {
        let inputs = self.inputs.as_ref()?;
        // An input nothing is linked to has Unreal's default.
        let term = |name: &str, or: f32| match inputs.get(name) {
            Some(e) => self.term(e, texture),
            None => Some(Term { texture: None, by: [or; 4], channel: None, tiling: None }),
        };
        // What the set's own map is multiplied by, and the plain value where neither has a map.
        let times = |name: &str, role: Role| {
            term(name, 0.0).filter(|t| t.texture.is_some() && t.texture == map(role)).map(|t| t.by)
        };
        let plain = |name: &str, or: f32| term(name, or).filter(|t| t.texture.is_none()).map(|t| t.by);
        let packed = [Role::Orm, Role::Mra, Role::Rma].into_iter().any(|r| map(r).is_some());
        let none = |roles: &[Role]| !packed && roles.iter().all(|r| map(*r).is_none());
        let rgb = |c: [f32; 4]| [c[0].max(0.0), c[1].max(0.0), c[2].max(0.0)];
        let unit = |c: [f32; 4]| c[0].clamp(0.0, 1.0);
        let one = |c: &[f32; 3]| c.iter().all(|v| (v - 1.0).abs() < 1e-4);
        let lit = |c: &[f32; 3]| c.iter().any(|v| *v > 0.0);
        let through = self.through(texture, means);
        let tiling = term("BaseColor", 0.0).filter(|t| t.texture.is_some() && t.texture == map(Role::BaseColor));
        Some(Numbers {
            uv_scale: tiling
                .and_then(|t| t.tiling)
                .filter(|t| t.iter().all(|v| *v > 0.0) && t.iter().any(|v| (v - 1.0).abs() > 1e-4)),
            base_color: times("BaseColor", Role::BaseColor).map(rgb).filter(|c| !one(c)),
            metallic: plain("Metallic", 0.0).filter(|_| none(&[Role::Metalness])).map(unit).filter(|m| *m > 0.0),
            roughness: plain("Roughness", 0.5).filter(|_| none(&[Role::Roughness, Role::Gloss])).map(unit),
            roughness_scale: times("Roughness", Role::Roughness).map(|c| c[0].max(0.0)).filter(|s| !one(&[*s; 3])),
            specular: plain("Specular", 0.5).map(unit).filter(|s| (s - 0.5).abs() > 1e-4),
            emissive: times("EmissiveColor", Role::Emissive)
                .map(rgb)
                .filter(|c| !one(c))
                .or_else(|| plain("EmissiveColor", 0.0).filter(|_| none(&[Role::Emissive])).map(rgb).filter(lit)),
            // Foliage's light through glows evenly; the Subsurface model's is as solid as its Opacity says.
            subsurface_opacity: through
                .and_then(|_| if self.foliage() { Some(0.0) } else { plain("Opacity", 1.0).map(unit) }),
            subsurface: through,
        })
    }
}

/// The part of a [`MaterialLook`] that a material's inputs give.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
struct Numbers {
    uv_scale: Option<[f32; 2]>,
    base_color: Option<[f32; 3]>,
    metallic: Option<f32>,
    roughness: Option<f32>,
    roughness_scale: Option<f32>,
    specular: Option<f32>,
    emissive: Option<[f32; 3]>,
    subsurface: Option<[f32; 3]>,
    subsurface_opacity: Option<f32>,
}

impl Numbers {
    /// What both say; where they differ, neither is right for the set.
    fn agreed(self, o: Self) -> Self {
        fn same<T: PartialEq + Copy>(a: Option<T>, b: Option<T>) -> Option<T> {
            if a == b { a } else { None }
        }
        let subsurface = same(self.subsurface, o.subsurface);
        Self {
            uv_scale: same(self.uv_scale, o.uv_scale),
            base_color: same(self.base_color, o.base_color),
            metallic: same(self.metallic, o.metallic),
            roughness: same(self.roughness, o.roughness),
            roughness_scale: same(self.roughness_scale, o.roughness_scale),
            specular: same(self.specular, o.specular),
            emissive: same(self.emissive, o.emissive),
            subsurface_opacity: subsurface.and(same(self.subsurface_opacity, o.subsurface_opacity)),
            subsurface,
        }
    }

    fn put(self, look: &mut MaterialLook) {
        look.base_color = self.base_color.map(|[r, g, b]| [r, g, b, 1.0]);
        look.uv_scale = self.uv_scale;
        look.metallic = self.metallic;
        look.roughness = self.roughness;
        look.roughness_scale = self.roughness_scale;
        look.specular = self.specular;
        look.emissive = self.emissive;
        look.subsurface = self.subsurface;
        look.subsurface_opacity = self.subsurface_opacity;
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Blend {
    Masked,
    Translucent,
    /// Opaque, or a mode (additive, modulate) there's nothing like here.
    Other,
}

impl Blend {
    /// An `EBlendMode`, by name or by the byte older files have.
    fn parse(v: &Value) -> Self {
        match (v.as_str(), v.as_u64()) {
            (Some("BLEND_Masked"), _) | (_, Some(1)) => Blend::Masked,
            (Some("BLEND_Translucent"), _) | (_, Some(2)) => Blend::Translucent,
            _ => Blend::Other,
        }
    }
}

/// A package's path as `/Game/…` paths are matched to it: lowercase, without its extension.
fn key(package: &str) -> String {
    package.rsplit_once('.').map_or(package, |(p, _)| p).to_lowercase()
}

/// The packages of a pack, to find the one an object path names.
struct Packages(HashMap<String, Vec<(String, usize)>>);

impl Packages {
    fn new<'a>(packages: impl Iterator<Item = (usize, &'a str)>) -> Self {
        let mut by_name: HashMap<String, Vec<(String, usize)>> = HashMap::new();
        for (i, p) in packages {
            let k = key(p);
            by_name.entry(k.rsplit('/').next().unwrap_or(&k).to_owned()).or_default().push((k, i));
        }
        Self(by_name)
    }

    /// The package `object` (`/Game/Pack/T_Leaf.T_Leaf`) is in. A pack may hold the same content for several engine
    /// versions: the one nearest the package `from` is taken.
    fn find(&self, object: &str, from: &str) -> Option<usize> {
        let want = hoard_unreal::content_relative(object)?;
        let want = want.split('.').next()?.to_lowercase();
        let from = key(from);
        let shared = |k: &str| k.bytes().zip(from.bytes()).take_while(|(a, b)| a == b).count();
        self.0
            .get(want.rsplit('/').next()?)?
            .iter()
            .filter(|(k, _)| k.strip_suffix(want.as_str()).is_some_and(|dir| dir.is_empty() || dir.ends_with('/')))
            .max_by_key(|(k, _)| shared(k))
            .map(|(_, i)| *i)
    }
}

/// The pack's redirectors, which Unreal leaves where an asset was before it was renamed or moved: each with what it
/// points to.
struct Redirects {
    packages: Packages,
    /// Each one's path in the pack, and the package it points to (`/Game/Pack/T_Leaf`).
    to: Vec<(String, String)>,
}

impl Redirects {
    fn new(to: Vec<(String, String)>) -> Self {
        Self { packages: Packages::new(to.iter().enumerate().map(|(i, (path, _))| (i, path.as_str()))), to }
    }

    fn of_pack(conn: &Connection, pack_id: &str) -> Result<Self> {
        let to = conn
            .prepare(
                "SELECT path, json_extract(meta, '$.ue_dependencies[0]') FROM assets
                  WHERE pack_id = ?1 AND ext = 'uasset' AND json_extract(meta, '$.ue_class') = 'ObjectRedirector'
                    AND json_extract(meta, '$.ue_dependencies[0]') IS NOT NULL ORDER BY path",
            )?
            .query_map([pack_id], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        Ok(Self::new(to))
    }

    /// What `object` is called now, for a package `from`.
    fn follow<'a>(&'a self, object: &'a str, from: &str) -> &'a str {
        let mut object = object;
        // A few steps at most, in case they go round in a circle.
        for _ in 0..8 {
            let Some(i) = self.packages.find(object, from) else { break };
            object = &self.to[i].1;
        }
        object
    }

    /// Have `packages` answer to the names their packages had before too.
    fn add_to(&self, packages: &mut Packages) {
        for (path, to) in &self.to {
            if let Some(i) = packages.find(self.follow(to, path), path) {
                let old = key(path);
                let name = old.rsplit('/').next().unwrap_or(&old).to_owned();
                packages.0.entry(name).or_default().push((old, i));
            }
        }
    }
}

/// How material `i` is drawn. An instance only has its own say on what it overrides.
fn drawn(materials: &[Material], packages: &Packages, i: usize) -> Drawn {
    let mut d = resolved(materials, packages, i, 0);
    // Whether it's unlit can come from the instance, so its inputs are only read so once all is known.
    if d.shading == Shading::Unlit {
        d.unlit_inputs();
    }
    d
}

/// How material `i` is drawn, before an unlit one's inputs are read as such (see [`drawn`]).
fn resolved(materials: &[Material], packages: &Packages, i: usize, depth: usize) -> Drawn {
    let Material { package, json, inputs, switches, .. } = &materials[i];
    let textures = |into: &mut HashMap<String, String>| {
        let own = json["textures"].as_object().into_iter().flatten();
        into.extend(own.filter_map(|(k, v)| Some((k.clone(), v.as_str()?.to_owned()))));
    };
    #[expect(clippy::cast_possible_truncation, reason = "a fraction")]
    let clip = |v: &Value| v.as_f64().map(|c| c as f32);
    let Some(parent) = json["parent"].as_str() else {
        let mut d = Drawn {
            // An instance whose parent couldn't be read leaves it open; a material's default is opaque.
            blend: (json["unreal_class"] == "Material").then(|| Blend::parse(&json["BlendMode"])),
            clip: clip(&json["OpacityMaskClipValue"]).unwrap_or(CLIP),
            two_sided: json["TwoSided"].as_bool().unwrap_or(false),
            inputs: inputs.clone(),
            shading: Shading::parse(&json["ShadingModel"]),
            ..Drawn::default()
        };
        textures(&mut d.textures);
        return d;
    };
    let none = Map::new();
    let over = json["overrides"].as_object().unwrap_or(&none);
    let null = Value::Null;
    let value = |k: &str| over.get(k).unwrap_or(&null);
    let above = packages.find(parent, package).filter(|p| *p != i && depth < MAX_PARENTS);
    let mut d = if let Some(p) = above {
        resolved(materials, packages, p, depth + 1)
    } else {
        // Its parent isn't in the pack, but an instance also keeps a copy of what it takes from it.
        Drawn {
            blend: over.get("BlendMode").map(Blend::parse),
            clip: clip(value("OpacityMaskClipValue")).unwrap_or(CLIP),
            two_sided: value("TwoSided").as_bool().unwrap_or(false),
            ..Drawn::default()
        }
    };
    let overrides = |k: &str| over.get(&format!("bOverride_{k}")).and_then(Value::as_bool).unwrap_or(false);
    if overrides("BlendMode") {
        d.blend = Some(Blend::parse(value("BlendMode")));
    }
    if overrides("OpacityMaskClipValue") {
        d.clip = clip(value("OpacityMaskClipValue")).unwrap_or(CLIP);
    }
    if overrides("TwoSided") {
        d.two_sided = value("TwoSided").as_bool().unwrap_or(false);
    }
    if overrides("ShadingModel") {
        d.shading = Shading::parse(value("ShadingModel"));
    }
    let set = |k: &str| json[k].as_object().into_iter().flatten();
    #[expect(clippy::cast_possible_truncation, reason = "Unreal's are single precision")]
    d.scalars.extend(set("scalars").filter_map(|(k, v)| Some((k.clone(), v.as_f64()? as f32))));
    d.vectors.extend(set("vectors").map(|(k, v)| (k.clone(), hoard_unreal::graph::rgba(v))));
    d.switches.extend(switches.iter().map(|(k, on)| (k.clone(), *on)));
    textures(&mut d.textures);
    d
}

/// For each texture (by index) the materials sample, how they're drawn. A material with instances in the pack is there
/// to be their parent, so it only speaks for textures none of the others use.
fn users(materials: &[Material], textures: &Packages) -> HashMap<usize, Vec<Drawn>> {
    let packages = Packages::new(materials.iter().enumerate().map(|(i, m)| (i, m.package.as_str())));
    let parents: HashSet<usize> =
        materials.iter().filter_map(|m| packages.find(m.json["parent"].as_str()?, &m.package)).collect();
    let mut out: HashMap<usize, Vec<Drawn>> = HashMap::new();
    for is_parent in [false, true] {
        let mut found: HashMap<usize, Vec<Drawn>> = HashMap::new();
        for (i, m) in materials.iter().enumerate().filter(|(i, _)| parents.contains(i) == is_parent) {
            let d = drawn(materials, &packages, i);
            let used: HashSet<usize> = d.textures.values().filter_map(|t| textures.find(t, &m.package)).collect();
            for t in used {
                found.entry(t).or_default().push(d.clone());
            }
        }
        for (t, by) in found {
            out.entry(t).or_insert(by);
        }
    }
    out
}

/// The numbers the materials using a set's color map draw it with, where they agree. Where some are solid and some
/// aren't, it's drawn solid (see [`look`]), so the solid ones say.
fn numbers(
    users: &[Drawn],
    map: &dyn Fn(Role) -> Option<usize>,
    texture: &dyn Fn(&str) -> Option<usize>,
    means: &Means,
) -> Option<Numbers> {
    let mixed = users.iter().any(|d| d.blend != users[0].blend);
    users
        .iter()
        .filter(|d| !mixed || d.blend == Some(Blend::Other))
        .filter_map(|d| d.numbers(map, texture, means))
        .reduce(Numbers::agreed)
}

/// The look the materials using a color map give it: cut out or see-through when they all are. One drawing it solid
/// (the logs of a campfire whose smoke shares their texture) leaves it solid.
fn look(users: &[Drawn]) -> Option<MaterialLook> {
    let first = users.iter().find(|d| d.blend.is_some())?;
    if users.iter().any(|d| d.blend.is_some() && d.blend != first.blend) {
        return None;
    }
    let (mode, cutoff) = match first.blend? {
        Blend::Masked => ("mask", Some(first.clip)),
        Blend::Translucent => ("blend", None),
        Blend::Other => return None,
    };
    Some(MaterialLook {
        alpha_mode: Some(mode.to_owned()),
        alpha_cutoff: cutoff,
        double_sided: first.two_sided.then_some(true),
        ..MaterialLook::default()
    })
}

/// How solid the materials using a color map that has no alpha draw it, when they agree: what its opacity is multiplied by,
/// as a texture fading it out (by height, say) isn't one of the set's.
fn solidity(users: &[Drawn], texture: &dyn Fn(&str) -> Option<usize>) -> Option<f32> {
    let of = |d: &Drawn| Some(d.term(d.inputs.as_ref()?.get("Opacity")?, texture)?.by[0].clamp(0.0, 1.0));
    let first = of(users.first()?)?;
    users.iter().all(|d| of(d) == Some(first)).then_some(first)
}

/// Give a set the kinds of map it lacks that every material using its color map draws with it, whatever they're called
/// (`SwordMat_Metallic` beside `T_Sword_BaseColor`).
fn fill_in(f: &mut Found, users: &[Drawn], textures: &[Texture], texture: &dyn Fn(&str) -> Option<usize>) {
    let Some(color) = f.maps.iter().find(|(_, r, _)| *r == Role::BaseColor).map(|(i, ..)| *i) else { return };
    let mut each = users.iter().map(|d| d.maps(textures, texture));
    let Some(mut maps) = each.next().filter(|m| m.first().is_some_and(|(t, _)| *t == color)) else { return };
    for other in each {
        maps.retain(|m| other.contains(m));
    }
    let has = |r: Role| f.maps.iter().any(|(_, x, _)| x.family() == r.family());
    let packed = has(Role::Orm) || has(Role::Mra) || has(Role::Rma);
    maps.retain(|(t, role)| {
        let covered = match role {
            Role::Roughness => packed || has(Role::Gloss),
            Role::Metalness => packed,
            _ => false,
        };
        !covered && !has(*role) && f.maps.iter().all(|(i, ..)| i != t)
    });
    f.maps.extend(maps.into_iter().map(|(t, role)| (t, role, textures[t].size_px.map(resolution_label))));
    f.maps.sort_by_key(|(_, role, _)| *role);
}

/// Sets made of the maps a material is wired to (see [`Drawn::maps`]), for color maps that aren't in one already. A
/// material with instances in the pack is there to be their parent, unless it's `worn` (by asset id) by a model itself.
fn wired(
    materials: &[Material],
    textures: &[Texture],
    packages: &Packages,
    found: &[Found],
    worn: &HashSet<String>,
) -> Vec<Found> {
    let by_package = Packages::new(materials.iter().enumerate().map(|(i, m)| (i, m.package.as_str())));
    let parents: HashSet<usize> =
        materials.iter().filter_map(|m| by_package.find(m.json["parent"].as_str()?, &m.package)).collect();
    let mut taken: HashSet<usize> = found.iter().flat_map(|f| f.maps.iter().map(|(i, ..)| *i)).collect();
    let mut names: HashSet<String> = found.iter().map(|f| f.name.to_lowercase()).collect();
    let mut out = Vec::new();
    let mut wired: Vec<(&Material, Vec<(usize, Role)>)> = materials
        .iter()
        .enumerate()
        .filter(|(i, m)| !parents.contains(i) || worn.contains(&m.id))
        .map(|(i, m)| {
            let d = drawn(materials, &by_package, i);
            (m, d.maps(textures, &|path| packages.find(path, &m.package)))
        })
        // As for a set found by name: a color map alone is just a picture, unless it's what a model wears.
        .filter(|(m, maps)| maps.len() > 1 || maps.len() == 1 && worn.contains(&m.id))
        .collect();
    // One with more maps to a color map goes before one with that map alone.
    wired.sort_by_key(|(_, maps)| maps.len() == 1);
    for (m, maps) in wired {
        if taken.contains(&maps[0].0) {
            continue;
        }
        let mut maps: Vec<_> =
            maps.into_iter().map(|(t, role)| (t, role, textures[t].size_px.map(resolution_label))).collect();
        maps.sort_by_key(|(_, role, _)| *role);
        let (dir, base) = (dir_of(&m.package), base_name(&m.package));
        // Another set may have its name: then it's named after its color map.
        let name = [base, stem_of(&textures[maps[0].0].path)].map(|b| material_name(b, dir));
        let name = name.iter().find(|n| !names.contains(&n.to_lowercase())).unwrap_or(&name[0]).clone();
        names.insert(name.to_lowercase());
        taken.extend(maps.iter().map(|(i, ..)| *i));
        out.push(Found {
            path: set_path(&m.package),
            name,
            key: words(base).join("_"),
            maps,
            look: None,
            coat: None,
            sources: Vec::new(),
        });
    }
    out
}

/// A material's name without what says it's one.
fn base_name(package: &str) -> &str {
    let stem = stem_of(package);
    ["MI_", "M_"].iter().find_map(|p| stem.strip_prefix(p)).filter(|b| !b.is_empty()).unwrap_or(stem)
}

/// The path of a set named after the material in `package`.
fn set_path(package: &str) -> String {
    let (dir, stem) = (dir_of(package), stem_of(package));
    if dir.is_empty() { format!("{stem}.material") } else { format!("{dir}/{stem}.material") }
}

/// Sets for the materials models wear that no set is right for, as their color is mixed: maps painted for each (see
/// [`Drawn::coat`]), and its normal map. What's `worn` already (in `wears`) is left as it is.
fn painted(
    materials: &[Material],
    textures: &[Texture],
    packages: &Packages,
    means: &Means,
    found: &mut Vec<Found>,
    worn: &HashSet<String>,
    wears: &mut Vec<Wear>,
) {
    let by_package = Packages::new(materials.iter().enumerate().map(|(i, m)| (i, m.package.as_str())));
    let mut paths: HashSet<String> = found.iter().map(|f| f.path.to_lowercase()).collect();
    let dressed: HashSet<String> = wears.iter().map(|w| w.material.clone()).collect();
    for (i, m) in materials.iter().enumerate().filter(|(_, m)| worn.contains(&m.id) && !dressed.contains(&m.id)) {
        let d = drawn(materials, &by_package, i);
        let find = |path: &str| packages.find(path, &m.package);
        let Some((coat, look)) = d.coat(&find, means) else { continue };
        let path = set_path(&m.package);
        if !paths.insert(path.to_lowercase()) {
            continue;
        }
        let normal = d.inputs.as_ref().and_then(|i| d.term(i.get("Normal")?, &find));
        let normal = normal.filter(|t| t.tiling == Some([1.0; 2])).and_then(|t| t.texture);
        let map = |t: usize| {
            (t, textures[t].unreal_normal.unwrap_or(Role::NormalDx), textures[t].size_px.map(resolution_label))
        };
        let base = base_name(&m.package);
        found.push(Found {
            name: material_name(base, dir_of(&m.package)),
            key: words(base).join("_"),
            maps: normal.map(map).into_iter().collect(),
            look: Some(look.clone()).filter(|l| *l != MaterialLook::default()),
            coat: Some(coat),
            sources: Vec::new(),
            path: path.clone(),
        });
        wears.push(Wear { material: m.id.clone(), set: path, look });
    }
}

/// How `users` draw a set of maps. It's only cut out where it has something to be cut out by: an opacity map, or alpha in
/// its color map.
fn set_look(
    f: &Found,
    color: usize,
    users: &[Drawn],
    textures: &[Texture],
    find: &dyn Fn(&str) -> Option<usize>,
    means: &Means,
) -> MaterialLook {
    let map = |role: Role| f.maps.iter().find(|(_, r, _)| *r == role).map(|(i, ..)| *i);
    let mut drawn = MaterialLook::default();
    let mut solid = None;
    if textures[color].alpha || map(Role::Opacity).is_some() {
        drawn = look(users).unwrap_or_default();
    } else if let Some(l) = look(users).filter(|l| l.alpha_mode.as_deref() == Some("blend")) {
        solid = solidity(users, find).filter(|s| *s > 0.0 && *s < 1.0);
        drawn = solid.map_or_default(|_| l);
    }
    if let Some(n) = numbers(users, &map, find, means) {
        n.put(&mut drawn);
    }
    if let Some(s) = solid {
        drawn.base_color.get_or_insert([1.0; 4])[3] = s;
    }
    drawn
}

/// A set's color map.
fn color_of(f: &Found) -> Option<usize> {
    f.maps.iter().find(|(_, role, _)| *role == Role::BaseColor).map(|(i, ..)| *i)
}

/// What each material draws with (see [`Wear`]): the set whose color map its Base Color comes to. Where that's made in a
/// way that isn't followed, it's the set with a color map it samples, and of several the one it samples the most maps of, or
/// as many but more it sets itself: an instance also samples its parent's placeholders. A material mixing sets evenly has
/// none.
fn wears(
    materials: &[Material],
    textures: &[Texture],
    packages: &Packages,
    means: &Means,
    found: &[Found],
) -> Vec<Wear> {
    let by_package = Packages::new(materials.iter().enumerate().map(|(i, m)| (i, m.package.as_str())));
    let sets: HashMap<usize, &Found> = found.iter().rev().filter_map(|f| Some((color_of(f)?, f))).collect();
    let mut out = Vec::new();
    for (i, m) in materials.iter().enumerate() {
        let d = drawn(materials, &by_package, i);
        let find = |path: &str| packages.find(path, &m.package);
        let base = d.inputs.as_ref().map(|inputs| inputs.get("BaseColor").map(|e| d.term(e, &find)));
        let color = if let Some(Some(Some(term))) = base {
            // Followed to a texture, or to a plain color.
            term.texture
        } else if matches!(base, Some(Some(None))) && d.coat(&find, means).is_some() {
            // Its color is mixed in a way that can be painted: drawing one of the sets it samples would leave the mix
            // out (the Stone Golem's dark stone was drawn as its pale color map), so it's left to `painted`.
            continue;
        } else {
            let sampled: HashSet<usize> = d.textures.values().filter_map(|t| find(t)).collect();
            let own = m.json["textures"].as_object().into_iter().flatten();
            let own: HashSet<usize> = own.filter_map(|(_, t)| find(t.as_str()?)).collect();
            let uses = |f: &Found| {
                let of = |by: &HashSet<usize>| f.maps.iter().filter(|(t, ..)| by.contains(t)).count();
                (of(&sampled), of(&own))
            };
            let mut fits: Vec<((usize, usize), usize)> =
                sampled.iter().filter_map(|t| Some((uses(sets.get(t)?), *t))).collect();
            fits.sort_unstable_by(|a, b| b.cmp(a));
            match fits[..] {
                [(_, t)] => Some(t),
                [(most, t), (next, _), ..] if most > next => Some(t),
                _ => None,
            }
        };
        let Some((color, set)) = color.and_then(|c| Some((c, *sets.get(&c)?))) else { continue };
        let look = set_look(set, color, &[d], textures, &find, means);
        out.push(Wear { material: m.id.clone(), set: set.path.clone(), look });
    }
    out
}

/// Add the sets only the pack's Unreal materials tell of (see [`wired`]), and give the sets the look of the materials that
/// use their color map. Returns what each material draws with, for the models wearing them.
pub(super) fn add_looks(
    state: &AppState,
    rt: &Handle,
    conn: &Connection,
    pack_id: &str,
    textures: &[Texture],
    found: &mut Vec<Found>,
) -> Result<Vec<Wear>> {
    if textures.iter().all(|t| t.package.is_none()) {
        return Ok(Vec::new());
    }
    let functions = Functions::new(state, rt, conn, pack_id)?;
    let redirects = Redirects::of_pack(conn, pack_id)?;
    let files: Vec<(String, String, String, Option<String>)> = conn
        .prepare(
            "SELECT a.id, o.path, a.blob_hash, o.material FROM asset_origin o JOIN assets a ON a.id = o.asset_id
              WHERE a.pack_id = ?1 AND a.ext = 'json' AND o.class IN ('Material', 'MaterialInstanceConstant')
              ORDER BY o.path",
        )?
        .query_map([pack_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let worn: HashSet<String> = conn
        .prepare(
            "SELECT DISTINCT l.to_id FROM assets o JOIN asset_links l ON l.from_id = o.id AND l.rel = 'material'
              WHERE o.pack_id = ?1 AND o.kind = 'model'",
        )?
        .query_map([pack_id], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    let mut materials = Vec::new();
    for (id, package, hash, inputs) in files {
        let bytes = rt.block_on(state.blobs.read_all(&hash))?;
        match serde_json::from_slice(&bytes) {
            Ok(json) => {
                // An instance has its switches there instead.
                let mut json: Value = json;
                if let Some(parent) = json["parent"].as_str().map(|p| redirects.follow(p, &package).to_owned()) {
                    json["parent"] = parent.into();
                }
                let base = json["unreal_class"] == "Material";
                let read = inputs.as_deref();
                let switches = read.filter(|_| !base).and_then(|s| serde_json::from_str(s).ok()).unwrap_or_default();
                let inputs: Option<Inputs> = read.filter(|_| base).and_then(|i| serde_json::from_str(i).ok());
                let find = |path: &str| functions.find(redirects.follow(path, &package), &package);
                let inputs = inputs.map(|i| i.into_iter().map(|(k, e)| (k, expand(&e, &find))).collect());
                materials.push(Material { id, package, json, inputs, switches });
            }
            Err(e) => tracing::debug!(file = %package, error = %e, "unreadable converted material"),
        }
    }
    let mut packages = Packages::new(textures.iter().enumerate().filter_map(|(i, t)| Some((i, t.package.as_deref()?))));
    redirects.add_to(&mut packages);
    let means = means(state, rt, &materials, textures, &packages);
    let more = wired(&materials, textures, &packages, found, &worn);
    let paths: HashSet<String> = found.iter().map(|f| f.path.to_lowercase()).collect();
    found.extend(more.into_iter().filter(|f| !paths.contains(&f.path.to_lowercase())));
    let users = users(&materials, &packages);
    for f in found.iter_mut().filter(|f| f.look.is_none()) {
        let Some(color) = color_of(f) else { continue };
        let Some(users) = users.get(&color) else { continue };
        let from = textures[color].package.as_deref().unwrap_or_default();
        let find = |path: &str| packages.find(path, from);
        fill_in(f, users, textures, &find);
        f.look = Some(set_look(f, color, users, textures, &find, &means)).filter(|l| *l != MaterialLook::default());
    }
    let mut wears = wears(&materials, textures, &packages, &means, found);
    painted(&materials, textures, &packages, &means, found, &worn, &mut wears);
    Ok(wears)
}

/// The average colors of the textures the materials let light through by (see [`Means`]), from their thumbnails.
fn means(state: &AppState, rt: &Handle, materials: &[Material], textures: &[Texture], packages: &Packages) -> Means {
    let by_package = Packages::new(materials.iter().enumerate().map(|(i, m)| (i, m.package.as_str())));
    let used: HashSet<usize> = (0..materials.len())
        .filter_map(|i| drawn(materials, &by_package, i).through_maps(&|p| packages.find(p, &materials[i].package)))
        .collect();
    used.into_iter().filter_map(|i| Some((i, mean_color(state, rt, &textures[i])?))).collect()
}

/// A texture's average color, linear, from its thumbnail: what's see-through counts for less.
fn mean_color(state: &AppState, rt: &Handle, t: &Texture) -> Option<[f32; 3]> {
    let bytes = rt.block_on(state.blobs.read_all(t.thumb.as_ref()?)).ok()?;
    let img = image::load_from_memory(&bytes).ok()?.to_rgba8();
    let srgb = t.srgb != Some(false);
    let linear = |v: u8| {
        let v = f32::from(v) / 255.0;
        if !srgb {
            v
        } else if v <= 0.04045 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    let (mut sum, mut weight) = ([0.0f32; 3], 0.0f32);
    for p in img.pixels() {
        let w = f32::from(p[3]) / 255.0;
        for c in 0..3 {
            sum[c] += linear(p[c]) * w;
        }
        weight += w;
    }
    (weight > 0.0).then(|| sum.map(|s| s / weight))
}

/// The pack's material functions, each read when a material first calls it. They stay packages, as nothing else reads them.
struct Functions<'a> {
    state: &'a AppState,
    rt: &'a Handle,
    packages: Packages,
    hashes: Vec<String>,
    read: RefCell<HashMap<usize, Option<Rc<Function>>>>,
}

impl<'a> Functions<'a> {
    fn new(state: &'a AppState, rt: &'a Handle, conn: &Connection, pack_id: &str) -> Result<Self> {
        let files: Vec<(String, String)> = conn
            .prepare("SELECT path, blob_hash FROM assets WHERE pack_id = ?1 AND ext = 'uasset' ORDER BY path")?
            .query_map([pack_id], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        let packages = Packages::new(files.iter().enumerate().map(|(i, (path, _))| (i, path.as_str())));
        let hashes = files.into_iter().map(|(_, hash)| hash).collect();
        Ok(Self { state, rt, packages, hashes, read: RefCell::default() })
    }

    /// The function `object` names, for a material in the package `from`.
    fn find(&self, object: &str, from: &str) -> Option<Rc<Function>> {
        let i = self.packages.find(object, from)?;
        let read = || {
            let data = self
                .rt
                .block_on(self.state.blobs.read_all(&self.hashes[i]))
                .inspect_err(|e| tracing::debug!(function = %object, error = %format!("{e:#}"), "not read"))
                .ok()?;
            Function::read(&data, &hoard_unreal::parse(&data).ok()?).map(Rc::new)
        };
        self.read.borrow_mut().entry(i).or_insert_with(read).clone()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn material(name: &str, json: Value) -> Material {
        let package = format!("UE_5.6/Content/Pack/{name}.uasset");
        Material { id: name.to_owned(), package, json, inputs: None, switches: BTreeMap::new() }
    }

    fn base(name: &str, blend: &str, texture: &str) -> Material {
        let json = json!({ "unreal_class": "Material", "BlendMode": blend, "TwoSided": true,
                           "textures": { "Color": format!("/Game/Pack/{texture}.{texture}") } });
        material(name, json)
    }

    /// The look `materials` give the pack's only texture, `T_Leaf`.
    fn look_of(materials: &[Material]) -> Option<MaterialLook> {
        let textures = Packages::new([(0, "UE_5.6/Content/Pack/T_Leaf.uasset")].into_iter());
        users(materials, &textures).get(&0).and_then(|u| look(u))
    }

    fn mode(materials: &[Material]) -> Option<String> {
        look_of(materials).and_then(|l| l.alpha_mode)
    }

    #[test]
    fn masked_materials_cut_their_textures_out() {
        let l = look_of(&[base("M_Leaf", "BLEND_Masked", "T_Leaf")]).unwrap();
        assert_eq!((l.alpha_mode.as_deref(), l.alpha_cutoff, l.double_sided), (Some("mask"), Some(CLIP), Some(true)));
        assert_eq!(mode(&[base("M_Glass", "BLEND_Translucent", "T_Leaf")]).as_deref(), Some("blend"));
        assert_eq!(mode(&[base("M_Glow", "BLEND_Additive", "T_Leaf")]), None);
        assert_eq!(mode(&[base("M_Leaf", "BLEND_Masked", "T_Other")]), None);
        // Solid to one of them: solid.
        assert_eq!(
            mode(&[base("M_Logs", "BLEND_Opaque", "T_Leaf"), base("M_Smoke", "BLEND_Translucent", "T_Leaf")]),
            None
        );
    }

    #[test]
    fn an_instance_takes_after_its_parent() {
        let instance = |overrides: Value, textures: Value| {
            let parent = "/Game/Pack/M_Leaf.M_Leaf";
            let class = "MaterialInstanceConstant";
            let json = json!({ "unreal_class": class, "parent": parent, "overrides": overrides, "textures": textures });
            material("MI_Leaf", json)
        };
        let masked = || base("M_Leaf", "BLEND_Masked", "T_Leaf");
        assert_eq!(mode(&[masked(), instance(json!({}), json!({}))]).as_deref(), Some("mask"));
        // What it overrides is its own; a copy it doesn't override isn't.
        let solid = json!({ "bOverride_BlendMode": true, "BlendMode": "BLEND_Opaque" });
        assert_eq!(mode(&[masked(), instance(solid, json!({}))]), None);
        assert_eq!(
            mode(&[masked(), instance(json!({ "BlendMode": "BLEND_Opaque" }), json!({}))]).as_deref(),
            Some("mask")
        );
        // Its own texture in place of its parent's, whose clip value it overrides.
        let master = || base("M_Leaf", "BLEND_Masked", "T_Default");
        let own = json!({ "Color": "/Game/Pack/T_Leaf.T_Leaf" });
        let clip = json!({ "bOverride_OpacityMaskClipValue": true, "OpacityMaskClipValue": 0.5 });
        assert_eq!(look_of(&[master(), instance(clip, own.clone())]).unwrap().alpha_cutoff, Some(0.5));
        // Without its parent, the copy is all there is.
        assert_eq!(mode(&[instance(json!({ "BlendMode": "BLEND_Masked" }), own.clone())]).as_deref(), Some("mask"));
        assert_eq!(mode(&[instance(json!({}), own)]), None);
    }

    /// Unlit, a material's color is its Emissive Color, which isn't also a glow, and what Unreal grays out goes: whether
    /// the material is unlit or an instance makes it so.
    #[test]
    fn an_unlit_material_is_colored_by_its_emissive_color() {
        let tex = |name: &str| Expr::Texture { name: None, path: format!("/Game/Pack/{name}.{name}"), tiling: None };
        let inputs: Inputs = [
            ("BaseColor", tex("T_Unused")),
            ("EmissiveColor", tex("T_Toon")),
            ("Metallic", Expr::Value([1.0; 4])),
            ("OpacityMask", tex("T_Mask")),
        ]
        .map(|(k, e)| (k.to_owned(), e))
        .into();
        let parent = |model: &str| {
            let mut m = base("M_Toon", "BLEND_Masked", "T_Toon");
            m.json["ShadingModel"] = model.into();
            m.inputs = Some(inputs.clone());
            m
        };
        let instance = |over: Value| {
            let json = json!({ "unreal_class": "MaterialInstanceConstant", "parent": "/Game/Pack/M_Toon.M_Toon",
                "overrides": over });
            material("MI_Toon", json)
        };
        let unlit: Inputs = [
            ("BaseColor", tex("T_Toon")),
            ("OpacityMask", tex("T_Mask")),
            ("Roughness", Expr::Value([1.0; 4])),
            ("Specular", Expr::Value([0.0; 4])),
        ]
        .map(|(k, e)| (k.to_owned(), e))
        .into();
        let inputs_of = |materials: &[Material], i| {
            let packages = Packages::new(materials.iter().enumerate().map(|(i, m)| (i, m.package.as_str())));
            drawn(materials, &packages, i).inputs
        };
        assert_eq!(inputs_of(&[parent("MSM_Unlit")], 0), Some(unlit.clone()));
        assert_eq!(inputs_of(&[parent("MSM_DefaultLit")], 0), Some(inputs.clone()), "a lit one is as it was");
        // An instance takes its parent's shading model, unless it overrides it.
        assert_eq!(inputs_of(&[parent("MSM_Unlit"), instance(json!({}))], 1), Some(unlit.clone()));
        let to_unlit = json!({ "bOverride_ShadingModel": true, "ShadingModel": "MSM_Unlit" });
        assert_eq!(inputs_of(&[parent("MSM_DefaultLit"), instance(to_unlit)], 1), Some(unlit));
        let to_lit = json!({ "bOverride_ShadingModel": true, "ShadingModel": "MSM_DefaultLit" });
        assert_eq!(inputs_of(&[parent("MSM_Unlit"), instance(to_lit)], 1), Some(inputs.clone()));
    }

    /// A bark whose roughness map is doubled by an instance, and a leaf with light through it and no roughness map.
    #[test]
    fn inputs_say_how_a_set_is_lit() {
        let tex = |name: &str| Expr::Texture { name: None, path: format!("/Game/Pack/{name}.{name}"), tiling: None };
        let param = |name: &str, value| Expr::Scalar { name: name.into(), value };
        let times = |a, b| Expr::Multiply(Box::new(a), Box::new(b));
        let glow = Expr::Vector { name: "Glow".into(), value: [0.0; 4] };
        let through = Expr::Vector { name: "Through".into(), value: [0.1, 0.2, 0.0, 1.0] };
        let inputs: Inputs = [
            ("BaseColor", tex("T_Leaf")),
            ("Roughness", times(tex("T_Rough"), param("Roughness", 1.0))),
            ("Specular", param("Specular", 0.25)),
            ("EmissiveColor", times(glow, tex("T_Glow"))),
            ("SubsurfaceColor", through),
            ("Opacity", param("Opacity", 0.5)),
        ]
        .map(|(k, e)| (k.to_owned(), e))
        .into();
        let mut parent = base("M_Leaf", "BLEND_Opaque", "T_Leaf");
        parent.inputs = Some(inputs.clone());
        let instance = |model: &str| {
            let json = json!({ "unreal_class": "MaterialInstanceConstant", "parent": "/Game/Pack/M_Leaf.M_Leaf",
                "overrides": { "bOverride_ShadingModel": true, "ShadingModel": model },
                "scalars": { "Roughness": 2.0, "Specular": 0.05 },
                "vectors": { "Glow": { "r": 0.02, "g": 0.01, "b": 0.0, "a": 1.0 } } });
            material("MI_Leaf", json)
        };
        let names = ["T_Leaf", "T_Rough", "T_Glow"].map(|n| format!("UE_5.6/Content/Pack/{n}.uasset"));
        let packages = Packages::new(names.iter().enumerate().map(|(i, n)| (i, n.as_str())));
        let find = |path: &str| packages.find(path, &names[0]);
        let all = |r: Role| [Role::BaseColor, Role::Roughness, Role::Emissive].iter().position(|x| *x == r);
        let of = |materials: &[Material], map: &dyn Fn(Role) -> Option<usize>| {
            numbers(&users(materials, &packages)[&0], map, &find, &Means::new()).unwrap()
        };

        let solid = Numbers {
            roughness_scale: Some(2.0),
            specular: Some(0.05),
            emissive: Some([0.02, 0.01, 0.0]),
            ..Numbers::default()
        };
        assert_eq!(of(&[parent, instance("MSM_DefaultLit")], &all), solid);
        let mut parent = base("M_Leaf", "BLEND_Opaque", "T_Leaf");
        parent.inputs = Some(inputs.clone());
        let lit = Numbers { subsurface: Some([0.1, 0.2, 0.0]), subsurface_opacity: Some(0.5), ..solid };
        assert_eq!(of(&[parent, instance("MSM_Subsurface")], &all), lit);
        assert_eq!(lit.agreed(solid), solid, "only what they agree on");

        // With no roughness map of its own, a set takes the number.
        let mut plain = base("M_Leaf", "BLEND_Opaque", "T_Leaf");
        plain.inputs = Some([("Roughness".to_owned(), param("Roughness", 0.25))].into());
        let n = of(&[plain], &|r| (r == Role::BaseColor).then_some(0));
        assert_eq!(n, Numbers { roughness: Some(0.25), ..Numbers::default() });
    }

    #[test]
    fn foliage_lets_light_through_by_its_texture() {
        // Sunset's oak leaves: dark on the side lit, as most of their color is the light through them.
        let tex = |name: &str| Expr::Texture { name: None, path: format!("/Game/Pack/{name}.{name}"), tiling: None };
        let times = |a, b| Expr::Multiply(Box::new(a), Box::new(b));
        let param = |name: &str, value| Expr::Scalar { name: name.into(), value };
        let names = ["T_Leaf", "T_Leaf_SSS"].map(|n| format!("UE_5.6/Content/Pack/{n}.uasset"));
        let packages = Packages::new(names.iter().enumerate().map(|(i, n)| (i, n.as_str())));
        let find = |path: &str| packages.find(path, &names[0]);
        let map = |r: Role| (r == Role::BaseColor).then_some(0);
        let leaf = |model: &str, through: Option<Expr>| {
            let mut m = base("M_Leaf", "BLEND_Masked", "T_Leaf");
            m.json["ShadingModel"] = model.into();
            let color = ("BaseColor".to_owned(), tex("T_Leaf"));
            m.inputs = Some(through.map(|t| ("SubsurfaceColor".to_owned(), t)).into_iter().chain([color]).collect());
            m
        };
        let means: Means = [(1, [0.1, 0.4, 0.05])].into();
        let of = |m: Material, means: &Means| numbers(&users(&[m], &packages)[&0], &map, &find, means).unwrap();

        let by = Some(times(tex("T_Leaf_SSS"), param("Subsurface", 2.0)));
        let n = of(leaf("MSM_TwoSidedFoliage", by.clone()), &means);
        let part = |c: [f32; 3]| Some(c.map(|v| v * FOLIAGE_THROUGH));
        assert_eq!(n.subsurface, part([0.2, 0.8, 0.1]), "the texture's average, times its number");
        assert_eq!(n.subsurface_opacity, Some(0.0), "glowing evenly");
        assert_eq!(of(leaf("MSM_TwoSidedFoliage", None), &means).subsurface, None, "nothing wired");
        assert_eq!(of(leaf("MSM_DefaultLit", by.clone()), &means).subsurface, None, "only what lets light through");
        assert_eq!(of(leaf("MSM_TwoSidedFoliage", by), &Means::new()).subsurface, None, "an average not known");
    }

    fn texture(name: &str) -> Texture {
        Texture {
            id: name.to_owned(),
            path: format!("UE_5.6/Content/Pack/{name}.png"),
            hash: String::new(),
            thumb: None,
            size_px: Some(1024),
            alpha: false,
            package: Some(format!("UE_5.6/Content/Pack/{name}.uasset")),
            unreal_normal: Some(Role::NormalDx),
            srgb: None,
        }
    }

    /// A waterfall's color and normal maps, tiled by an instance, faded by a gradient that isn't.
    #[test]
    fn a_material_makes_a_set_of_what_its_wired_to() {
        let param = |name: &str, value| Expr::Scalar { name: name.into(), value };
        let tex = |name: &str, tiled: bool| {
            let tiling = Expr::Append(Box::new(param("X", 10.0)), Box::new(param("Y", 10.0)));
            let tiling = tiled.then(|| Box::new(tiling));
            Expr::Texture { name: None, path: format!("/Game/Pack/{name}.{name}"), tiling }
        };
        let foam = Expr::Vector { name: "Foam".into(), value: [1.0; 4] };
        let fade =
            Expr::Multiply(Box::new(param("Opacity", 1.0)), Box::new(Expr::Channel(0, Box::new(tex("Fade", false)))));
        let inputs: Inputs = [
            ("BaseColor", Expr::Lerp(Box::new(foam), Box::new(tex("Water", true)), Box::new(Expr::Value([1.0; 4])))),
            ("Normal", tex("Water_Normal", true)),
            ("Metallic", tex("Fade", false)),
            ("Opacity", fade),
        ]
        .map(|(k, e)| (k.to_owned(), e))
        .into();
        let mut parent = base("M_Falls", "BLEND_Translucent", "Water");
        parent.inputs = Some(inputs);
        let json = json!({ "unreal_class": "MaterialInstanceConstant", "parent": "/Game/Pack/M_Falls.M_Falls",
            "scalars": { "X": 2.0, "Y": 15.0, "Opacity": 0.8 } });
        let materials = [parent, material("MI_Falls", json)];
        let textures = ["Water", "Water_Normal", "Fade"].map(texture);
        let packages = Packages::new(textures.iter().enumerate().map(|(i, t)| (i, t.package.as_deref().unwrap())));

        let made = wired(&materials, &textures, &packages, &[], &HashSet::new());
        assert_eq!(made.len(), 1, "the instance's, not its parent's: {made:?}");
        let f = &made[0];
        assert_eq!((f.path.as_str(), f.name.as_str()), ("UE_5.6/Content/Pack/MI_Falls.material", "Falls"));
        let maps: Vec<_> = f.maps.iter().map(|(i, r, _)| (*i, *r)).collect();
        assert_eq!(maps, [(0, Role::BaseColor), (1, Role::NormalDx)], "not the one tiled another way");

        let users = users(&materials, &packages);
        let find = |path: &str| packages.find(path, &materials[0].package);
        let map = |r: Role| f.maps.iter().find(|(_, x, _)| *x == r).map(|(i, ..)| *i);
        assert_eq!(numbers(&users[&0], &map, &find, &Means::new()).unwrap().uv_scale, Some([2.0, 15.0]));
        assert_eq!(solidity(&users[&0], &find), Some(0.8));

        // A set found by name gets the map its name left out, but not a second of a kind it has.
        let mut named = Found { maps: vec![f.maps[0].clone(), (2, Role::Roughness, None)], ..f.clone() };
        fill_in(&mut named, &users[&0], &textures, &find);
        let maps: Vec<_> = named.maps.iter().map(|(i, r, _)| (*i, *r)).collect();
        assert_eq!(maps, [(0, Role::BaseColor), (1, Role::NormalDx), (2, Role::Roughness)]);
        let mut whole = Found { maps: vec![f.maps[0].clone(), (2, Role::Normal, None)], ..f.clone() };
        fill_in(&mut whole, &users[&0], &textures, &find);
        assert_eq!(whole.maps.len(), 2);

        // With a set of that name already, it's named after its color map; with one of its color map, there's no need.
        let set = |name: &str, maps| Found { name: name.to_owned(), maps, ..f.clone() };
        let wired = |found: &[Found]| wired(&materials, &textures, &packages, found, &HashSet::new());
        assert_eq!(wired(&[set("Falls", Vec::new())])[0].name, "Water");
        assert_eq!(wired(&[set("Other", f.maps.clone())]).len(), 0);
    }

    /// What a model's slot wears is the set its material draws with, as that material draws it.
    #[test]
    fn a_masked_material_is_cut_out_by_its_mask() {
        let tex = |name: &str| Expr::Texture { name: None, path: format!("/Game/Pack/{name}.{name}"), tiling: None };
        let inputs: Inputs =
            [("BaseColor", tex("Leaf")), ("OpacityMask", tex("Leaf_Mask"))].map(|(k, e)| (k.to_owned(), e)).into();
        let textures = ["Leaf", "Leaf_Mask"].map(texture);
        let packages = Packages::new(textures.iter().enumerate().map(|(i, t)| (i, t.package.as_deref().unwrap())));
        let leaf = |blend: &str| {
            let mut m = base("M_Leaf", blend, "Leaf");
            m.inputs = Some(inputs.clone());
            m
        };
        let maps = |m: Material| {
            let made = wired(&[m], &textures, &packages, &[], &HashSet::new());
            made.first().map(|f| f.maps.iter().map(|(i, r, _)| (*i, *r)).collect::<Vec<_>>())
        };
        assert_eq!(maps(leaf("BLEND_Masked")), Some(vec![(0, Role::BaseColor), (1, Role::Opacity)]));
        assert_eq!(maps(leaf("BLEND_Opaque")), None, "a mask it doesn't use: its color map alone is no set");
    }

    #[test]
    fn each_material_wears_its_set_its_own_way() {
        let tex = |name: &str| Expr::Texture { name: None, path: format!("/Game/Pack/{name}.{name}"), tiling: None };
        let wired_to = |name: &str, blend: &str, texture: &str| {
            let mut m = base(name, blend, texture);
            m.inputs = Some([("BaseColor".to_owned(), tex(texture))].into());
            m
        };
        let sampling = |name: &str, textures: &[&str]| {
            let textures: Map<String, Value> =
                textures.iter().map(|t| ((*t).to_owned(), json!(format!("/Game/Pack/{t}.{t}")))).collect();
            material(name, json!({ "unreal_class": "Material", "BlendMode": "BLEND_Opaque", "textures": textures }))
        };
        let materials = [
            wired_to("M_Logs", "BLEND_Opaque", "Fire"),
            wired_to("M_Smoke", "BLEND_Translucent", "Fire"),
            wired_to("M_Sky", "BLEND_Opaque", "Sky"),
            // Their wiring isn't known: the set most of whose maps it samples, or none if two tie.
            sampling("M_Bark", &["Fire", "Bark", "Bark_Normal"]),
            sampling("M_Mix", &["Fire", "Sky"]),
            // It also samples its parent's placeholder, which fits as well as its own.
            sampling("M_Parent", &["Fire"]),
            {
                let mut m = sampling("MI_Sky", &[]);
                m.json = json!({ "unreal_class": "MaterialInstanceConstant", "parent": "/Game/Pack/M_Parent.M_Parent",
                                 "textures": { "Own": "/Game/Pack/Sky.Sky" } });
                m
            },
            // Its color map darkened where a mask says: painted, not drawn as the color map's set.
            {
                let dark = Expr::Vector { name: "Dark".into(), value: [0.1, 0.1, 0.1, 1.0] };
                let mask = Expr::Channel(1, Box::new(tex("Sky")));
                let tint = Expr::Lerp(Box::new(dark), Box::new(Expr::Value([1.0; 4])), Box::new(mask));
                let mut m = sampling("M_Stone", &["Bark", "Bark_Normal", "Sky"]);
                m.inputs =
                    Some([("BaseColor".to_owned(), Expr::Multiply(Box::new(tint), Box::new(tex("Bark"))))].into());
                m
            },
        ];
        let mut textures = ["Fire", "Bark", "Bark_Normal", "Sky"].map(texture);
        textures[0].alpha = true;
        let packages = Packages::new(textures.iter().enumerate().map(|(i, t)| (i, t.package.as_deref().unwrap())));
        let set = |name: &str, maps| Found {
            path: format!("{name}.material"),
            name: name.to_owned(),
            key: String::new(),
            maps,
            look: None,
            coat: None,
            sources: Vec::new(),
        };
        let mut found = vec![
            set("Fire", vec![(0, Role::BaseColor, None)]),
            set("Bark", vec![(1, Role::BaseColor, None), (2, Role::NormalDx, None)]),
        ];
        assert_eq!(wired(&materials, &textures, &packages, &found, &HashSet::new()).len(), 0, "just a picture");
        let worn = HashSet::from(["M_Sky".to_owned()]);
        found.extend(wired(&materials, &textures, &packages, &found, &worn));
        assert_eq!(found.len(), 3, "a lone color map a model wears");

        let wears = wears(&materials, &textures, &packages, &Means::new(), &found);
        let of = |name: &str| wears.iter().find(|w| w.material == name);
        let (logs, smoke) = (of("M_Logs").unwrap(), of("M_Smoke").unwrap());
        assert_eq!((logs.set.as_str(), smoke.set.as_str()), ("Fire.material", "Fire.material"));
        assert_eq!((logs.look.alpha_mode.as_deref(), smoke.look.alpha_mode.as_deref()), (None, Some("blend")));
        assert_eq!(of("M_Sky").unwrap().set, found[2].path);
        assert_eq!(of("M_Bark").unwrap().set, "Bark.material");
        assert!(of("M_Mix").is_none());
        assert_eq!(of("MI_Sky").unwrap().set, found[2].path, "the one it sets itself");
        assert!(of("M_Stone").is_none(), "left to be painted");
    }

    /// The UE4 mannequin: a body of plastic with rubber where a mask says, and a logo of the same plastic cut out by another,
    /// by a switch its instance sets.
    #[test]
    fn mixed_materials_are_painted() {
        let tex = |name: &str| Expr::Texture { name: None, path: format!("/Game/Pack/{name}.{name}"), tiling: None };
        let channel = |c, name: &str| Expr::Channel(c, Box::new(tex(name)));
        let switch = |a: Expr, b: Expr| Expr::Switch { name: "Logo".into(), on: false, a: Box::new(a), b: Box::new(b) };
        let body = || Expr::Vector { name: "Body".into(), value: [0.5, 0.4, 0.3, 1.0] };
        let mixed = Expr::Lerp(Box::new(body()), Box::new(tex("Rubber")), Box::new(channel(2, "Mask")));
        let normal = Expr::Texture { name: Some("N".into()), path: "/Game/Pack/Body_N.Body_N".into(), tiling: None };
        let mut parent = base("M_Body", "BLEND_Masked", "Mask");
        parent.inputs = Some(
            [
                ("BaseColor", switch(body(), mixed)),
                ("OpacityMask", switch(channel(3, "Logo"), Expr::Value([1.0; 4]))),
                ("Normal", normal),
                ("AmbientOcclusion", Expr::Scalar { name: "AO".into(), value: 0.0 }),
            ]
            .map(|(k, e)| (k.to_owned(), e))
            .into(),
        );
        let instance = |name: &str, vectors: Value| {
            let json = json!({ "unreal_class": "MaterialInstanceConstant", "parent": "/Game/Pack/M_Body.M_Body",
                "textures": { "N": "/Game/Pack/Logo_N.Logo_N" }, "vectors": vectors });
            material(name, json)
        };
        let mut logo = instance("MI_Logo", json!({ "Body": { "r": 1.0, "g": 0.0, "b": 0.0, "a": 1.0 } }));
        logo.switches.insert("Logo".to_owned(), true);
        let materials = [parent, logo, instance("MI_Spare", json!({}))];
        let textures = ["Rubber", "Mask", "Logo", "Body_N", "Logo_N"].map(texture);
        let packages = Packages::new(textures.iter().enumerate().map(|(i, t)| (i, t.package.as_deref().unwrap())));
        let worn = HashSet::from(["M_Body".to_owned(), "MI_Logo".to_owned()]);
        let (mut found, mut worn_sets) = (Vec::new(), Vec::new());
        painted(&materials, &textures, &packages, &Means::new(), &mut found, &worn, &mut worn_sets);
        let [body, logo] = &found[..] else { panic!("only what models wear: {found:?}") };

        let whole = |map| Paint::Texture { map, tiling: Some([1.0; 2]) };
        assert_eq!((body.path.as_str(), body.name.as_str()), ("UE_5.6/Content/Pack/M_Body.material", "Body"));
        assert_eq!(body.maps, [(3, Role::NormalDx, Some("1K".to_owned()))]);
        let coat = body.coat.as_ref().unwrap();
        let plastic = Paint::Value([0.5, 0.4, 0.3, 1.0]);
        assert_eq!(coat.color, Paint::lerp(plastic, whole(0), Paint::channel(2, whole(1))));
        assert_eq!((&coat.opacity, &body.look), (&None, &None), "solid, though its material can be cut out");
        assert_eq!((&coat.roughness, &coat.metallic), (&Paint::Value([0.5; 4]), &Paint::Value([0.0; 4])));
        assert_eq!(coat.occlusion, Paint::Value([1.0; 4]), "one number all over isn't occlusion");

        assert_eq!(logo.maps[0].0, 4, "its own normal map");
        let coat = logo.coat.as_ref().unwrap();
        assert_eq!(coat.color, Paint::Value([1.0, 0.0, 0.0, 1.0]));
        assert_eq!(coat.opacity, Some(Paint::channel(3, whole(2))));
        let look = &worn_sets[1].look;
        assert_eq!((look.alpha_mode.as_deref(), look.alpha_cutoff), (Some("mask"), Some(CLIP)));

        // One that has a set already keeps it.
        let (mut again, mut wears) = (Vec::new(), worn_sets);
        painted(&materials, &textures, &packages, &Means::new(), &mut again, &worn, &mut wears);
        assert!(again.is_empty() && wears.len() == 2);
    }

    /// A champagne bottle: dark glass where a mask says, its label elsewhere, and the wine's color glowing through.
    #[test]
    fn a_painted_material_lets_light_through() {
        let tex = |name: &str| Expr::Texture { name: None, path: format!("/Game/Pack/{name}.{name}"), tiling: None };
        let glass = Expr::Vector { name: "Glass".into(), value: [0.04, 0.03, 0.0, 1.0] };
        let color =
            Expr::Lerp(Box::new(glass), Box::new(tex("Label")), Box::new(Expr::Channel(0, Box::new(tex("Mask")))));
        let wine = Expr::Vector { name: "Wine".into(), value: [0.16, 0.11, 0.0, 1.0] };
        let json = json!({ "unreal_class": "Material", "BlendMode": "BLEND_Opaque", "ShadingModel": "MSM_Subsurface" });
        let mut bottle = material("M_Bottle", json);
        bottle.inputs = Some(
            [("BaseColor", color), ("SubsurfaceColor", wine), ("Opacity", Expr::Value([0.3; 4]))]
                .map(|(k, e)| (k.to_owned(), e))
                .into(),
        );
        let textures = ["Label", "Mask"].map(texture);
        let packages = Packages::new(textures.iter().enumerate().map(|(i, t)| (i, t.package.as_deref().unwrap())));
        let worn = HashSet::from(["M_Bottle".to_owned()]);
        let (mut found, mut wears) = (Vec::new(), Vec::new());
        painted(&[bottle], &textures, &packages, &Means::new(), &mut found, &worn, &mut wears);
        let look = &wears[0].look;
        assert_eq!((look.subsurface, look.subsurface_opacity), (Some([0.16, 0.11, 0.0]), Some(0.3)));
    }

    #[test]
    fn finds_the_package_for_the_same_engine_version() {
        let p = Packages::new(
            [
                (0, "UE_5.4/Content/Pack/T_Leaf.uasset"),
                (1, "UE_5.6/Content/Pack/T_Leaf.uasset"),
                (2, "x/BigPack/T_Leaf.uasset"),
            ]
            .into_iter(),
        );
        assert_eq!(p.find("/Game/Pack/T_Leaf.T_Leaf", "UE_5.6/Content/Pack/M_Leaf.uasset"), Some(1));
        assert_eq!(p.find("/Game/Pack/T_Leaf.T_Leaf", "UE_5.4/Content/Pack/M_Leaf.uasset"), Some(0));
        assert_eq!(p.find("/Game/Elsewhere/T_Leaf.T_Leaf", "UE_5.4/Content/Pack/M_Leaf.uasset"), None);
    }

    /// A renamed texture is found by its old name, through one redirector or several.
    #[test]
    fn finds_what_was_renamed() {
        let mut p = Packages::new([(7, "UE_5.3/Content/Pack/T_Leaf.uasset")].into_iter());
        let redirect =
            |from: &str, to: &str| (format!("UE_5.3/Content/Pack/{from}.uasset"), format!("/Game/Pack/{to}"));
        let redirects = Redirects::new(vec![
            redirect("Leaf_Tex", "T_Leaf"),
            redirect("Leaf", "Leaf_Tex"),
            redirect("A", "B"),
            redirect("B", "A"),
        ]);
        let from = "UE_5.3/Content/Pack/M_Leaf.uasset";
        assert_eq!(redirects.follow("/Game/Pack/Leaf.Leaf", from), "/Game/Pack/T_Leaf");
        assert_eq!(redirects.follow("/Game/Pack/M_Other.M_Other", from), "/Game/Pack/M_Other.M_Other");
        redirects.add_to(&mut p);
        for name in ["T_Leaf", "Leaf_Tex", "Leaf"] {
            assert_eq!(p.find(&format!("/Game/Pack/{name}.{name}"), from), Some(7), "{name}");
        }
        assert_eq!(p.find("/Game/Pack/A.A", from), None, "a circle ends");
    }

    /// A parent that names itself, or two that name each other, end.
    #[test]
    fn circular_parents_end() {
        let of = |name: &str, parent: &str| {
            material(
                name,
                json!({ "unreal_class": "MaterialInstanceConstant", "parent": format!("/Game/Pack/{parent}.x") }),
            )
        };
        assert_eq!(mode(&[of("A", "B"), of("B", "A"), of("C", "C")]), None);
    }
}
