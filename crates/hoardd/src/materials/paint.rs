//! Maps made for a material that has none of its own to show. An Unreal material can mix its color from several textures
//! (the UE4 mannequin is plastic, metal and rubber, each where a mask says), which neither glTF nor the 3D viewer can be
//! told to do. So what its inputs come to is worked out for each pixel, as Unreal would, and painted into a color map and
//! an occlusion/roughness/metalness map. They're kept as derivatives of the material (see [`kind`]).

use std::collections::HashMap;

use anyhow::{Context, Result};
use image::{Rgba, Rgba32FImage, RgbaImage};
use rusqlite::Connection;
use serde_json::{Value, json};
use tokio::runtime::Handle;

use super::{MODEL_PX, Role, Texture};
use crate::{AppState, db};

/// Goes up when what's painted changes, so materials painted before are painted again.
const REVISION: u32 = 1;
/// The most textures mixed into one.
const MAX_TEXTURES: usize = 16;
/// What a painted map's derivative kind starts with.
const KIND: &str = "painted-";

/// What an input comes to, with nothing left to look up: linear values, and textures by their place in the pack's list.
#[derive(Debug, Clone, PartialEq)]
pub(super) enum Paint {
    /// A single number is in all four.
    Value([f32; 4]),
    Texture {
        map: usize,
        /// How many times it repeats, across and down. It's evened out where that isn't known.
        tiling: Option<[f32; 2]>,
    },
    Channel(usize, Box<Paint>),
    Multiply(Box<Paint>, Box<Paint>),
    Add(Box<Paint>, Box<Paint>),
    Lerp(Box<Paint>, Box<Paint>, Box<Paint>),
}

impl Paint {
    pub(super) fn channel(c: usize, of: Paint) -> Paint {
        match of {
            Paint::Value(v) => Paint::Value([v.get(c).copied().unwrap_or(0.0); 4]),
            of => Paint::Channel(c, Box::new(of)),
        }
    }

    pub(super) fn multiply(a: Paint, b: Paint) -> Paint {
        match (a, b) {
            (Paint::Value(a), Paint::Value(b)) => Paint::Value(std::array::from_fn(|i| a[i] * b[i])),
            (a, b) => Paint::Multiply(Box::new(a), Box::new(b)),
        }
    }

    pub(super) fn add(a: Paint, b: Paint) -> Paint {
        match (a, b) {
            (Paint::Value(a), Paint::Value(b)) => Paint::Value(std::array::from_fn(|i| a[i] + b[i])),
            (a, b) => Paint::Add(Box::new(a), Box::new(b)),
        }
    }

    pub(super) fn one_minus(p: Paint) -> Paint {
        Paint::add(Paint::Value([1.0; 4]), Paint::multiply(p, Paint::Value([-1.0; 4])))
    }

    /// Whether it's black all over, as far as can be told without looking at its textures.
    pub(super) fn is_black(&self) -> bool {
        match self {
            Paint::Value([r, g, b, _]) => [r, g, b].iter().all(|v| **v <= 0.0),
            Paint::Texture { .. } => false,
            Paint::Channel(_, of) => of.is_black(),
            Paint::Multiply(a, b) => a.is_black() || b.is_black(),
            Paint::Add(a, b) | Paint::Lerp(a, b, _) => a.is_black() && b.is_black(),
        }
    }

    pub(super) fn lerp(a: Paint, b: Paint, by: Paint) -> Paint {
        match (a, b, by) {
            (a, b, _) if a == b => a,
            (Paint::Value(a), Paint::Value(b), Paint::Value(by)) => Paint::Value(mix(a, b, by[0])),
            (a, b, by) => Paint::Lerp(Box::new(a), Box::new(b), Box::new(by)),
        }
    }

    /// Each texture in it, with how it's tiled.
    fn textures(&self, out: &mut Vec<(usize, Option<[f32; 2]>)>) {
        match self {
            Paint::Value(_) => {}
            Paint::Texture { map, tiling } => {
                if !out.contains(&(*map, *tiling)) {
                    out.push((*map, *tiling));
                }
            }
            Paint::Channel(_, of) => of.textures(out),
            Paint::Multiply(a, b) | Paint::Add(a, b) => [a, b].into_iter().for_each(|p| p.textures(out)),
            Paint::Lerp(a, b, by) => [a, b, by].into_iter().for_each(|p| p.textures(out)),
        }
    }

    fn json(&self, file: &dyn Fn(usize) -> Value) -> Value {
        match self {
            Paint::Value(v) => json!(v),
            Paint::Texture { map, tiling } => json!({ "file": file(*map), "tiling": tiling }),
            Paint::Channel(c, of) => json!({ "channel": (["r", "g", "b", "a"][*c]), "of": of.json(file) }),
            Paint::Multiply(a, b) => json!({ "multiply": [a.json(file), b.json(file)] }),
            Paint::Add(a, b) => json!({ "add": [a.json(file), b.json(file)] }),
            Paint::Lerp(a, b, by) => json!({ "from": a.json(file), "to": b.json(file), "by": by.json(file) }),
        }
    }
}

fn mix(a: [f32; 4], b: [f32; 4], by: f32) -> [f32; 4] {
    std::array::from_fn(|i| a[i] + (b[i] - a[i]) * by)
}

/// All that's painted of a material.
#[derive(Debug, Clone, PartialEq)]
pub(super) struct Coat {
    pub(super) color: Paint,
    /// What it's cut out by, for a material that's cut out.
    pub(super) opacity: Option<Paint>,
    pub(super) occlusion: Paint,
    pub(super) roughness: Paint,
    pub(super) metallic: Paint,
    /// What it glows, when it does.
    pub(super) glow: Option<Paint>,
}

impl Coat {
    fn parts(&self) -> impl Iterator<Item = &Paint> {
        [&self.color, &self.occlusion, &self.roughness, &self.metallic]
            .into_iter()
            .chain(&self.opacity)
            .chain(&self.glow)
    }

    /// Whether there's more to it than one color, and no more than can be painted.
    pub(super) fn needed(&self) -> bool {
        let mut seen = Vec::new();
        self.color.textures(&mut seen);
        self.opacity.iter().for_each(|o| o.textures(&mut seen));
        !seen.is_empty() && self.textures().len() <= MAX_TEXTURES
    }

    /// The textures it's painted from.
    pub(super) fn textures(&self) -> Vec<usize> {
        let mut used = Vec::new();
        self.parts().for_each(|p| p.textures(&mut used));
        let mut maps: Vec<usize> = used.into_iter().map(|(map, _)| map).collect();
        maps.sort_unstable();
        maps.dedup();
        maps
    }

    /// How it's painted and from what, for the material's file, whose hash so changes when either does.
    pub(super) fn json(&self, textures: &[Texture], dir: &str) -> Value {
        let file = |i: usize| json!(db::strip_dir(&textures[i].path, dir));
        let from = |i: &usize| json!({ "file": file(*i), "hash": textures[*i].hash, "srgb": textures[*i].srgb });
        let mut out = json!({
            "revision": REVISION,
            "from": self.textures().iter().map(from).collect::<Vec<_>>(),
            "base_color": self.color.json(&file),
            "opacity": self.opacity.as_ref().map(|o| o.json(&file)),
            "occlusion": self.occlusion.json(&file),
            "roughness": self.roughness.json(&file),
            "metalness": self.metallic.json(&file),
        });
        if let Some(glow) = &self.glow {
            out["emissive"] = glow.json(&file);
        }
        out
    }

    /// Paint its maps: the color as sRGB with what it's cut out by in alpha, and occlusion, roughness and metalness in red,
    /// green and blue, and what it glows as sRGB.
    pub(super) fn paint(&self, state: &AppState, rt: &Handle, textures: &[Texture]) -> Result<Vec<(Role, RgbaImage)>> {
        let mut files = HashMap::new();
        for i in self.textures() {
            let t = &textures[i];
            let ext = t.path.rsplit('.').next().unwrap_or_default();
            let whole = super::reads_whole(Role::BaseColor, ext, t.size_px);
            let hash = if whole { Some(&t.hash) } else { t.thumb.as_ref() };
            let hash = hash.with_context(|| format!("{} can't be read", t.path))?;
            let bytes = rt.block_on(state.blobs.read_all(hash))?;
            let img = image::load_from_memory(&bytes).with_context(|| t.path.clone())?.to_rgba8();
            files.insert(i, linear(&img, t.srgb.unwrap_or(true)));
        }
        Ok(self.paint_from(&files))
    }

    fn paint_from(&self, files: &HashMap<usize, Rgba32FImage>) -> Vec<(Role, RgbaImage)> {
        let opacity = self.opacity.clone().unwrap_or(Paint::Value([1.0; 4]));
        let color = draw(&[&self.color, &opacity], files, |v| {
            let [r, g, b, _] = v[0];
            [srgb(r), srgb(g), srgb(b), byte(v[1][0])]
        });
        let packed = draw(&[&self.occlusion, &self.roughness, &self.metallic], files, |v| {
            [byte(v[0][0]), byte(v[1][0]), byte(v[2][0]), 255]
        });
        let mut maps = vec![(Role::BaseColor, color), (Role::Orm, packed)];
        if let Some(glow) = &self.glow {
            let glow = draw(&[glow], files, |v| [srgb(v[0][0]), srgb(v[0][1]), srgb(v[0][2]), 255]);
            maps.push((Role::Emissive, glow));
        }
        maps
    }
}

/// `img` in linear light, no bigger than what's painted.
fn linear(img: &RgbaImage, srgb: bool) -> Rgba32FImage {
    let (w, h) = img.dimensions();
    let most = w.max(h).max(1);
    let fit = |v: u32| if most > MODEL_PX { (v * MODEL_PX / most).max(1) } else { v };
    let small = image::imageops::resize(img, fit(w), fit(h), image::imageops::FilterType::Triangle);
    let value = |v: u8| {
        let c = f32::from(v) / 255.0;
        if !srgb {
            c
        } else if c <= 0.04045 {
            c / 12.92
        } else {
            ((c + 0.055) / 1.055).powf(2.4)
        }
    };
    let values: [f32; 256] = std::array::from_fn(|v| value(v as u8));
    Rgba32FImage::from_fn(small.width(), small.height(), |x, y| {
        let px = small.get_pixel(x, y).0;
        Rgba(std::array::from_fn(|i| if i < 3 { values[usize::from(px[i])] } else { f32::from(px[i]) / 255.0 }))
    })
}

fn byte(v: f32) -> u8 {
    (v.clamp(0.0, 1.0) * 255.0).round() as u8
}

fn srgb(v: f32) -> u8 {
    let v = v.clamp(0.0, 1.0);
    byte(if v <= 0.003_130_8 { v * 12.92 } else { 1.055 * v.powf(1.0 / 2.4) - 0.055 })
}

/// One repeat of each texture, at the size it's painted, by the texture and how it's tiled.
type Layers = Vec<((usize, Option<[f32; 2]>), Rgba32FImage)>;

/// An image of what `of` come to, each pixel made of their values by `to`.
fn draw(of: &[&Paint], files: &HashMap<usize, Rgba32FImage>, to: impl Fn(&[[f32; 4]]) -> [u8; 4]) -> RgbaImage {
    let mut used = Vec::new();
    for p in of {
        p.textures(&mut used);
    }
    used.retain(|(map, _)| files.contains_key(map));
    // As big as it takes to show the finest of them.
    let mut size = [1u32; 2];
    for (map, tiling) in &used {
        let (w, h) = files[map].dimensions();
        for (i, v) in [w, h].into_iter().enumerate() {
            let times = tiling.map_or(0.0, |t| t[i].abs());
            size[i] = size[i].max(((v as f32 * times).round() as u32).min(MODEL_PX));
        }
    }
    let layers: Layers = used
        .into_iter()
        .map(|(map, tiling)| {
            let img = &files[&map];
            let one = |i: usize| match tiling {
                Some(t) => ((size[i] as f32 / t[i].abs().max(1e-3)).round() as u32).clamp(1, MODEL_PX),
                None => 1,
            };
            let (w, h) = (one(0), one(1));
            let layer = if img.dimensions() == (w, h) {
                img.clone()
            } else {
                image::imageops::resize(img, w, h, image::imageops::FilterType::Triangle)
            };
            ((map, tiling), layer)
        })
        .collect();
    let mut values = vec![[0.0; 4]; of.len()];
    RgbaImage::from_fn(size[0], size[1], |x, y| {
        let at = [(x as f32 + 0.5) / size[0] as f32, (y as f32 + 0.5) / size[1] as f32];
        for (v, p) in values.iter_mut().zip(of) {
            *v = value(p, &layers, at);
        }
        Rgba(to(&values))
    })
}

/// What `p` comes to at a point of the surface.
fn value(p: &Paint, layers: &Layers, at: [f32; 2]) -> [f32; 4] {
    match p {
        Paint::Value(v) => *v,
        Paint::Texture { map, tiling } => {
            let Some((_, img)) = layers.iter().find(|(k, _)| k == &(*map, *tiling)) else { return [0.0; 4] };
            let times = tiling.unwrap_or([1.0; 2]);
            let pixel = |i: usize, px: u32| ((at[i] * times[i]).rem_euclid(1.0) * px as f32) as u32;
            img.get_pixel(pixel(0, img.width()).min(img.width() - 1), pixel(1, img.height()).min(img.height() - 1)).0
        }
        Paint::Channel(c, of) => [value(of, layers, at)[*c]; 4],
        Paint::Multiply(a, b) => {
            let (a, b) = (value(a, layers, at), value(b, layers, at));
            std::array::from_fn(|i| a[i] * b[i])
        }
        Paint::Add(a, b) => {
            let (a, b) = (value(a, layers, at), value(b, layers, at));
            std::array::from_fn(|i| a[i] + b[i])
        }
        Paint::Lerp(a, b, by) => mix(value(a, layers, at), value(b, layers, at), value(by, layers, at)[0]),
    }
}

/// The derivative a material's painted map is kept as.
pub(super) fn kind(role: Role) -> String {
    format!("{KIND}{}", role.as_str())
}

/// The maps painted for a material, by role, with their files' hashes.
pub(crate) fn painted(conn: &Connection, material: &str) -> Result<Vec<(Role, String)>> {
    let mut stmt = conn.prepare_cached(
        "SELECT kind, blob_hash FROM derivatives WHERE asset_id = ?1 AND kind LIKE 'painted-%' ORDER BY kind",
    )?;
    let rows: Vec<(String, String)> =
        stmt.query_map([material], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
    Ok(rows.into_iter().filter_map(|(kind, hash)| Some((Role::parse(kind.strip_prefix(KIND)?)?, hash))).collect())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A glow adds up, and is kept as a map of its own.
    #[test]
    fn a_glow_is_painted() {
        let tex = Paint::Texture { map: 0, tiling: Some([1.0; 2]) };
        let coat = Coat {
            color: tex.clone(),
            opacity: None,
            occlusion: Paint::Value([1.0; 4]),
            roughness: Paint::one_minus(Paint::Value([0.25; 4])),
            metallic: Paint::Value([0.0; 4]),
            glow: Some(Paint::add(
                Paint::multiply(tex, Paint::Value([1.0, 0.0, 0.0, 1.0])),
                Paint::Value([0.0, 1.0, 0.0, 0.0]),
            )),
        };
        assert_eq!(coat.roughness, Paint::Value([0.75; 4]));
        let files = HashMap::from([(0, linear(&RgbaImage::from_pixel(2, 2, Rgba([255; 4])), true))]);
        let made = coat.paint_from(&files);
        let (role, glow) = made.last().unwrap();
        assert_eq!((*role, glow.get_pixel(1, 1).0), (Role::Emissive, [255, 255, 0, 255]));
        assert!(Paint::multiply(Paint::Value([0.0; 4]), Paint::Texture { map: 0, tiling: None }).is_black());
    }

    /// Half plastic and half rubber by a mask's blue, with the rubber's texture repeated, and cut out above.
    #[test]
    fn layers_are_painted_where_their_mask_says() {
        let tex = |map, times: f32| Paint::Texture { map, tiling: Some([times; 2]) };
        let coat = Coat {
            color: Paint::lerp(
                Paint::Value([0.5, 0.25, 0.0, 1.0]),
                Paint::multiply(tex(1, 2.0), Paint::Value([0.5; 4])),
                Paint::channel(2, tex(0, 1.0)),
            ),
            opacity: Some(Paint::channel(3, tex(0, 1.0))),
            occlusion: Paint::Value([1.0; 4]),
            roughness: Paint::lerp(Paint::Value([0.2; 4]), Paint::Value([0.6; 4]), Paint::channel(2, tex(0, 1.0))),
            metallic: Paint::Value([0.0; 4]),
            glow: None,
        };
        assert!(coat.needed());
        assert_eq!(coat.textures(), [0, 1]);
        // Blue and solid below, nothing and clear above.
        let mask = RgbaImage::from_fn(8, 8, |_, y| Rgba(if y < 4 { [0, 0, 0, 0] } else { [0, 0, 255, 255] }));
        // White on the left of each repeat.
        let grain = RgbaImage::from_fn(4, 4, |x, _| Rgba([if x < 2 { 255 } else { 0 }; 4]));
        let files = HashMap::from([(0, linear(&mask, false)), (1, linear(&grain, true))]);
        let made = coat.paint_from(&files);
        let [(Role::BaseColor, color), (Role::Orm, packed)] = &made[..] else { panic!("{made:?}") };
        assert_eq!(color.dimensions(), (8, 8));
        assert_eq!(color.get_pixel(0, 0).0, [188, 137, 0, 0], "linear colors saved as sRGB");
        let below: Vec<u8> = (0..8).map(|x| color.get_pixel(x, 7).0[0]).collect();
        assert_eq!(below, [188, 188, 0, 0, 188, 188, 0, 0]);
        assert_eq!(color.get_pixel(0, 7).0[3], 255);
        assert_eq!((packed.get_pixel(0, 0).0, packed.get_pixel(0, 7).0), ([255, 51, 0, 255], [255, 153, 0, 255]));
    }

    #[test]
    fn what_never_varies_is_worked_out_once() {
        let tex = || Paint::Texture { map: 0, tiling: None };
        let half = || Paint::Value([0.5; 4]);
        assert_eq!(Paint::lerp(half(), half(), tex()), half(), "the same on both sides of a mask");
        assert_eq!(Paint::multiply(half(), half()), Paint::Value([0.25; 4]));
        let plain = Coat {
            color: half(),
            opacity: None,
            occlusion: half(),
            roughness: Paint::channel(0, tex()),
            metallic: half(),
            glow: None,
        };
        assert!(!plain.needed(), "one color doesn't need painting");
        // Tiled who knows how: its average.
        let stripes = RgbaImage::from_fn(4, 4, |x, _| Rgba([if x % 2 == 0 { 255 } else { 0 }; 4]));
        let made = draw(&[&tex()], &HashMap::from([(0, linear(&stripes, false))]), |v| v[0].map(byte));
        assert_eq!(made.dimensions(), (1, 1));
        assert!(made.get_pixel(0, 0).0.iter().all(|v| v.abs_diff(128) <= 1), "{made:?}");
    }
}
