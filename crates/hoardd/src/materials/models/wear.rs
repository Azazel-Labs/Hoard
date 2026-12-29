//! A model dressed in the materials in its slots, for drawing: each slot's maps and numbers (an Unreal model's
//! `slot_looks`, see [`super::link_unreal_slots`], or else the material's own look) put on as glTF takes them, the way
//! the material's own sphere is drawn from them.

use std::collections::{BTreeMap, HashMap, HashSet};

use anyhow::Result;
use hoard_core::MaterialLook;
use hoard_render::Finish;
use hoard_render::sphere::{Alpha, Maps, Packed};
use image::{Rgba, RgbaImage};
use polysmelt::mesh::{Sampling, Samplings, UvTransform};
use rusqlite::{Connection, OptionalExtension as _};
use serde_json::{Value, json};

use crate::AppState;
use crate::materials::{MODEL_PX, Role, as_read_at, sphere_maps};
use crate::meshes::{Image, Material, Mesh};

/// What a model's slots wear.
#[derive(Debug, Default)]
pub(crate) struct Outfit {
    slots: BTreeMap<String, Slot>,
    /// The slots whose material nobody knows (`unknown_slots`), drawn in a checker where they have no color map of
    /// their own (see [`hoard_render::UNKNOWN`]).
    unknown: HashSet<String>,
    /// The maps' files, by hash, once fetched.
    files: HashMap<String, Vec<u8>>,
}

#[derive(Debug, Clone, PartialEq)]
struct Slot {
    look: MaterialLook,
    /// One for each role.
    maps: Vec<Map>,
}

#[derive(Debug, Clone, PartialEq)]
struct Map {
    role: Role,
    hash: String,
    srgb: Option<bool>,
}

/// What model `id` wears, its maps still to [`Outfit::fetch`]; `None` when its slots wear nothing known and none
/// has a material nobody knows.
pub(crate) fn outfit(conn: &Connection, id: &str) -> Result<Option<Outfit>> {
    type Row = (Option<String>, Option<String>, Option<String>);
    let row: Option<Row> = conn
        .prepare_cached(
            "SELECT json_extract(meta, '$.material_slots'), json_extract(meta, '$.slot_looks'),
                    json_extract(meta, '$.unknown_slots') FROM assets WHERE id = ?1",
        )?
        .query_row([id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))
        .optional()?;
    let Some((materials, looks, unknown)) = row else { return Ok(None) };
    let unknown: HashSet<String> = unknown.map(|u| serde_json::from_str(&u)).transpose()?.unwrap_or_default();
    let materials: BTreeMap<String, String> =
        materials.map(|m| serde_json::from_str(&m)).transpose()?.unwrap_or_default();
    let looks: BTreeMap<String, MaterialLook> =
        looks.map(|l| serde_json::from_str(&l)).transpose()?.unwrap_or_default();
    // A map's own file where it can be read and isn't slow to, else its thumbnail; each role's largest first. A
    // thumbnail is small, and was scaled down unweighted by opacity before that was put right: thin cut-out shapes
    // in one (grass) are darkened.
    let mut stmt = conn.prepare_cached(
        "SELECT m.role, a.blob_hash, a.thumb_hash, json_extract(a.meta, '$.ue_srgb'),
                lower(a.ext) IN ('png', 'jpg', 'jpeg', 'tga')
                  AND MAX(COALESCE(json_extract(a.meta, '$.width'), 99999),
                          COALESCE(json_extract(a.meta, '$.height'), 99999)) <= 4096
           FROM material_maps m JOIN assets a ON a.id = m.texture_id
          WHERE m.material_id = ?1 ORDER BY json_extract(a.meta, '$.width') DESC, a.path",
    )?;
    // A slot without a look of its own (a Unity model's, linked by name or prefab) wears its material's: how it cuts
    // out, its finish and its maps, as the viewer shows it, rather than its color map alone (foliage came out as
    // black cards).
    let mut own_look = conn.prepare_cached("SELECT json_extract(meta, '$.look') FROM assets WHERE id = ?1")?;
    let mut slots = BTreeMap::new();
    for (slot, material) in &materials {
        let (look, own) = if let Some(look) = looks.get(slot) {
            (look.clone(), false)
        } else {
            let look: Option<String> = own_look.query_row([material], |r| r.get(0)).optional()?.flatten();
            (look.and_then(|l| serde_json::from_str(&l).ok()).unwrap_or_default(), true)
        };
        let painted = crate::materials::painted(conn, material)?;
        let mut maps: Vec<Map> = painted.into_iter().map(|(role, hash)| Map { role, hash, srgb: None }).collect();
        let mut rows = stmt.query([material])?;
        while let Some(r) = rows.next()? {
            let Some(role) = Role::parse(&r.get::<_, String>(0)?) else { continue };
            let hash: Option<String> = r.get(if r.get(4)? { 1 } else { 2 })?;
            if let Some(hash) = hash.filter(|_| maps.iter().all(|m| m.role != role)) {
                maps.push(Map { role, hash, srgb: r.get(3)? });
            }
        }
        // Nothing to put on but gray: what the file has is left.
        if own && maps.is_empty() && look.base_color.is_none() {
            continue;
        }
        slots.insert(slot.clone(), Slot { look, maps });
    }
    Ok((!slots.is_empty() || !unknown.is_empty()).then(|| Outfit { slots, unknown, files: HashMap::new() }))
}

/// A slot's maps as glTF takes them: color with its opacity in alpha, the normal map green up, and occlusion, roughness
/// and metalness in one. Each as a PNG.
#[derive(Debug, Default)]
struct Baked {
    color: Option<Vec<u8>>,
    normal: Option<Vec<u8>>,
    packed: Option<Vec<u8>>,
    glow: Option<Vec<u8>>,
    /// Multiplies the color map, or is the color.
    tint: [f32; 4],
    roughness: f32,
    metallic: f32,
    normal_scale: f32,
    uv: Option<UvTransform>,
    alpha: Alpha,
    double_sided: bool,
    finish: Finish,
}

impl Outfit {
    /// Read the maps' files.
    pub(crate) async fn fetch(&mut self, state: &AppState) -> Result<()> {
        for m in self.slots.values().flat_map(|s| &s.maps) {
            if !self.files.contains_key(&m.hash) {
                self.files.insert(m.hash.clone(), state.blobs.read_all(&m.hash).await?.to_vec());
            }
        }
        Ok(())
    }

    /// `mesh` wearing this, as a GLB for the renderer. A slot this has nothing for stays as the file has it, but
    /// for one whose material nobody knows, which is marked so.
    pub(crate) fn glb(&self, mut mesh: Mesh) -> Result<Vec<u8>> {
        // The same material in two slots is worked out once.
        let mut done: Vec<(&Slot, Material, Value)> = Vec::new();
        let mut finishes: HashMap<String, Value> = HashMap::new();
        for i in 0..mesh.materials.len() {
            let name = mesh.materials[i].name.clone();
            let Some(slot) = self.slots.get(&name) else { continue };
            let at = if let Some(at) = done.iter().position(|(s, ..)| *s == slot) {
                at
            } else {
                let Some(baked) = self.bake(slot) else { continue };
                let (material, finish) = put_on(baked, &mut mesh.images)?;
                done.push((slot, material, finish));
                done.len() - 1
            };
            let (_, material, finish) = &done[at];
            mesh.materials[i].clone_from(material);
            mesh.materials[i].name.clone_from(&name);
            finishes.insert(name, finish.clone());
        }
        for name in &self.unknown {
            if !finishes.contains_key(name) {
                finishes.insert(name.clone(), json!({ "extras": { hoard_render::UNKNOWN: true } }));
            }
        }
        let glb = mesh.to_glb()?;
        if finishes.is_empty() {
            return Ok(glb);
        }
        // What polysmelt's material has no place for: see-through by a map's alpha, and the renderer's own.
        let (mut doc, bin) = crate::formats::read_glb(&glb)?;
        for m in doc["materials"].as_array_mut().into_iter().flatten() {
            let Some(finish) = m["name"].as_str().and_then(|n| finishes.get(n)) else { continue };
            for (key, value) in finish.as_object().into_iter().flatten() {
                m[key] = value.clone();
            }
        }
        crate::webglb::write_glb(&doc, &bin)
    }

    fn bake(&self, slot: &Slot) -> Option<Baked> {
        let mut by_role = HashMap::new();
        let cut = crate::materials::by_alpha(Some(&slot.look));
        for m in &slot.maps {
            // A TGA has nothing at its start that says so.
            let read = |bytes: &[u8]| {
                image::load_from_memory(bytes)
                    .or_else(|e| image::load_from_memory_with_format(bytes, image::ImageFormat::Tga).map_err(|_| e))
            };
            match self.files.get(&m.hash).map(|bytes| read(bytes)) {
                Some(Ok(img)) => {
                    by_role.insert(m.role, as_read_at(img.to_rgba8(), m.role, m.srgb, MODEL_PX, cut));
                }
                Some(Err(e)) => tracing::debug!(map = %m.hash, error = %e, "unreadable map"),
                None => {}
            }
        }
        sphere_maps(by_role, Some(&slot.look)).map(bake)
    }
}

/// Make a material of `baked`, its images added to `images`, and what goes in its glTF besides.
fn put_on(baked: Baked, images: &mut Vec<Image>) -> Result<(Material, Value)> {
    let mut add = |png: Option<Vec<u8>>| {
        png.map(|bytes| {
            images.push(Image { bytes: bytes.into(), mime: "image/png" });
            images.len() - 1
        })
    };
    let read = Sampling { transform: baked.uv, ..Sampling::default() };
    let mut m = Material::plain("", baked.tint);
    m.color_image = add(baked.color);
    m.normal_image = add(baked.normal);
    m.metallic_roughness_image = add(baked.packed);
    m.emissive_image = add(baked.glow);
    // How bright it is goes in the finish: here it only has to be there for its map to be written.
    m.emissive = baked.finish.glow.map(|g| f32::from(u8::from(g > 0.0)));
    m.roughness = baked.roughness;
    m.metallic = baked.metallic;
    m.normal_scale = baked.normal_scale;
    m.double_sided = baked.double_sided;
    m.sampling = Samplings { color: read, normal: read, metallic_roughness: read, occlusion: read, emissive: read };
    let mut gltf = json!({ "extras": { Finish::KEY: serde_json::to_value(baked.finish)? } });
    match baked.alpha {
        Alpha::Opaque => gltf["alphaMode"] = json!("OPAQUE"),
        Alpha::Blend => gltf["alphaMode"] = json!("BLEND"),
        Alpha::Mask(cutoff) => {
            gltf["alphaMode"] = json!("MASK");
            gltf["alphaCutoff"] = json!(cutoff);
        }
    }
    Ok((m, gltf))
}

fn png(img: &RgbaImage) -> Option<Vec<u8>> {
    use image::codecs::png::{CompressionType, FilterType, PngEncoder};
    let mut out = Vec::new();
    // Only the renderer reads it, right away.
    img.write_with_encoder(PngEncoder::new_with_quality(&mut out, CompressionType::Fast, FilterType::Sub)).ok()?;
    Some(out)
}

/// `map` at another's size. Only an opacity or a packed map is, whose alpha is nothing to weight it by.
fn sized(map: &RgbaImage, (w, h): (u32, u32)) -> std::borrow::Cow<'_, RgbaImage> {
    if map.dimensions() == (w, h) {
        return std::borrow::Cow::Borrowed(map);
    }
    std::borrow::Cow::Owned(crate::materials::shrink(map, w, h, false))
}

/// A sphere's maps as a model's, meaning what they do there (see `hoard_render::sphere`).
fn bake(maps: Maps) -> Baked {
    let f = maps.factors;
    let packed = packed(&maps);
    // An opacity map says what's there in place of the color's alpha, and cuts out when the material doesn't say how.
    let mut tint = f.base_color.unwrap_or(if maps.base_color.is_some() { [1.0; 4] } else { [0.6, 0.6, 0.6, 1.0] });
    let alpha = match f.alpha {
        Alpha::Opaque if maps.opacity.is_some() => Alpha::Mask(0.5),
        alpha => alpha,
    };
    if alpha == Alpha::Opaque || maps.opacity.is_some() {
        tint[3] = 1.0;
    }
    let mut color = maps.base_color;
    if let Some(opacity) = &maps.opacity {
        let size = color.as_ref().map_or(opacity.dimensions(), RgbaImage::dimensions);
        let color = color.get_or_insert_with(|| RgbaImage::from_pixel(size.0, size.1, Rgba([255; 4])));
        for (p, o) in color.pixels_mut().zip(sized(opacity, size).pixels()) {
            p.0[3] = o.0[0];
        }
    } else if let Some(color) = color.as_mut().filter(|_| alpha == Alpha::Opaque) {
        for p in color.pixels_mut() {
            p.0[3] = 255;
        }
    }
    let normal = maps.normal.map(|mut n| {
        for p in n.pixels_mut().filter(|_| maps.normal_dx) {
            p.0[1] = 255 - p.0[1];
        }
        n
    });
    let moved =
        f.uv_scale.iter().any(|s| (s - 1.0).abs() > f32::EPSILON) || f.uv_offset.iter().any(|o| o.abs() > f32::EPSILON);
    Baked {
        color: color.as_ref().and_then(png),
        normal: normal.as_ref().and_then(png),
        glow: maps.emissive.as_ref().and_then(png),
        tint,
        roughness: if packed.is_some() { 1.0 } else { f.roughness.unwrap_or(0.6) },
        metallic: if packed.is_some() { 1.0 } else { f.metallic.unwrap_or(0.0) },
        normal_scale: f.normal_scale,
        // Offsets are given with v up, and glTF's runs down.
        uv: moved.then_some(UvTransform {
            offset: [f.uv_offset[0], -f.uv_offset[1]],
            rotation: 0.0,
            scale: f.uv_scale,
        }),
        alpha,
        double_sided: f.double_sided,
        finish: Finish {
            specular: f.specular,
            occlusion: if packed.is_some() { f.occlusion_strength } else { 0.0 },
            through: f.subsurface.unwrap_or_default(),
            solid: f.subsurface_opacity,
            glow: f.emissive.unwrap_or(if maps.emissive.is_some() { [1.0; 3] } else { [0.0; 3] }),
        },
        packed: packed.as_ref().and_then(png),
    }
}

/// Occlusion, roughness and metalness in one map's red, green and blue, at the size of the largest that has any of them;
/// `None` when none does.
fn packed(maps: &Maps) -> Option<RgbaImage> {
    let f = &maps.factors;
    let all = [&maps.roughness, &maps.metalness, &maps.ao, &maps.cavity];
    let sizes = all.into_iter().flatten().chain(maps.packed.as_ref().map(|(i, _)| i)).map(RgbaImage::dimensions);
    let size = sizes.max_by_key(|(w, h)| u64::from(*w) * u64::from(*h))?;
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    let plain = [255, byte(f.roughness.unwrap_or(0.6)), byte(f.metallic.unwrap_or(0.0)), 255];
    let mut out = RgbaImage::from_pixel(size.0, size.1, Rgba(plain));
    let mut put = |map: Option<&RgbaImage>, set: &dyn Fn(&mut [u8; 4], [u8; 4])| {
        if let Some(map) = map {
            for (p, s) in out.pixels_mut().zip(sized(map, size).pixels()) {
                set(&mut p.0, s.0);
            }
        }
    };
    if let Some((map, layout)) = &maps.packed {
        let [ao, rough, metal] = match layout {
            Packed::Orm => [0, 1, 2],
            Packed::Mra => [2, 1, 0],
            Packed::Rma => [2, 0, 1],
        };
        put(Some(map), &|p, s| *p = [s[ao], s[rough], s[metal], 255]);
    }
    put(maps.roughness.as_ref(), &|p, s| {
        let r = if maps.gloss { 255 - s[0] } else { s[0] };
        p[1] = byte(f32::from(r) / 255.0 * f.roughness_scale);
    });
    put(maps.metalness.as_ref(), &|p, s| p[2] = s[0]);
    put(maps.ao.as_ref(), &|p, s| p[0] = s[0]);
    put(maps.cavity.as_ref(), &|p, s| p[0] = byte(f32::from(p[0]) / 255.0 * (0.5 + f32::from(s[0]) / 510.0)));
    Some(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    use polysmelt::mesh::Prim;

    fn flat(px: [u8; 4]) -> Vec<u8> {
        png(&RgbaImage::from_pixel(2, 2, Rgba(px))).unwrap()
    }

    fn look(json: Value) -> MaterialLook {
        serde_json::from_value(json).unwrap()
    }

    fn quad(material: usize, x: f32) -> Prim {
        Prim {
            positions: vec![[x, 0.0, 0.0], [x + 1.0, 0.0, 0.0], [x + 1.0, 1.0, 0.0], [x, 1.0, 0.0]],
            normals: vec![[0.0, 0.0, 1.0]; 4],
            uvs: vec![[0.0, 1.0], [1.0, 1.0], [1.0, 0.0], [0.0, 0.0]],
            indices: vec![0, 1, 2, 0, 2, 3],
            material,
            ..Prim::default()
        }
    }

    #[test]
    fn each_slot_is_drawn_as_its_material_draws_it() {
        let map = |role, hash: &str| Map { role, hash: hash.to_owned(), srgb: None };
        let outfit = Outfit {
            slots: BTreeMap::from([
                (
                    "MI_Leaf".to_owned(),
                    Slot {
                        look: look(json!({"alpha_mode": "mask", "alpha_cutoff": 0.3, "double_sided": true,
                            "base_color": [0.5, 1.0, 0.5, 1.0], "uv_scale": [2.0, 3.0], "specular": 0.1})),
                        maps: vec![map(Role::BaseColor, "green"), map(Role::Opacity, "half")],
                    },
                ),
                (
                    "MI_Rock".to_owned(),
                    Slot {
                        look: look(json!({"roughness_scale": 0.5})),
                        maps: vec![
                            map(Role::BaseColor, "clear"),
                            map(Role::NormalDx, "up"),
                            map(Role::Roughness, "rough"),
                        ],
                    },
                ),
                (
                    "MI_Smoke".to_owned(),
                    Slot {
                        look: look(json!({"alpha_mode": "blend", "emissive": [4.0, 1.0, 0.0]})),
                        maps: vec![map(Role::BaseColor, "clear")],
                    },
                ),
            ]),
            files: HashMap::from([
                ("green".to_owned(), flat([0, 255, 0, 255])),
                ("half".to_owned(), flat([128, 128, 128, 255])),
                ("clear".to_owned(), flat([200, 10, 10, 0])),
                ("up".to_owned(), flat([128, 200, 230, 255])),
                ("rough".to_owned(), flat([200, 200, 200, 255])),
            ]),
            unknown: HashSet::from(["MI_Lost".to_owned()]),
        };
        let names = ["MI_Leaf", "MI_Rock", "MI_Smoke", "Other", "MI_Lost"];
        let mesh = Mesh {
            prims: (0..5).map(|i| quad(i, i as f32)).collect(),
            materials: names.map(|n| Material::plain(n, [0.5, 0.5, 0.5, 1.0])).to_vec(),
            images: Vec::new(),
            skeleton: Vec::new(),
        };
        let (doc, bin) = crate::formats::read_glb(&outfit.glb(mesh).unwrap()).unwrap();
        let by_name =
            |name: &str| doc["materials"].as_array().unwrap().iter().find(|m| m["name"] == name).unwrap().clone();
        let pixel = |texture: &Value| {
            let source = doc["textures"][texture["index"].as_u64().unwrap() as usize]["source"].as_u64().unwrap();
            let view = &doc["bufferViews"][doc["images"][source as usize]["bufferView"].as_u64().unwrap() as usize];
            let at = view["byteOffset"].as_u64().unwrap_or(0) as usize;
            let bytes = &bin[at..at + view["byteLength"].as_u64().unwrap() as usize];
            image::load_from_memory(bytes).unwrap().to_rgba8().get_pixel(0, 0).0
        };
        let leaf = by_name("MI_Leaf");
        assert_eq!((leaf["alphaMode"].as_str(), leaf["doubleSided"].as_bool()), (Some("MASK"), Some(true)));
        let color = &leaf["pbrMetallicRoughness"]["baseColorTexture"];
        assert_eq!(pixel(color), [0, 255, 0, 128], "cut out by its opacity map");
        assert_eq!(color["extensions"]["KHR_texture_transform"]["scale"], json!([2.0, 3.0]));
        assert_eq!(leaf["pbrMetallicRoughness"]["baseColorFactor"], json!([0.5, 1.0, 0.5, 1.0]));
        let finish: Finish = serde_json::from_value(leaf["extras"][Finish::KEY].clone()).unwrap();
        assert!((finish.specular - 0.1).abs() < 1e-6);

        let rock = by_name("MI_Rock");
        assert_eq!(rock["alphaMode"], "OPAQUE");
        let rock_maps = &rock["pbrMetallicRoughness"];
        assert_eq!(pixel(&rock_maps["baseColorTexture"])[3], 255, "alpha an opaque material doesn't use");
        assert_eq!(pixel(&rock["normalTexture"])[1], 55, "green turned up");
        assert_eq!(pixel(&rock_maps["metallicRoughnessTexture"]), [255, 100, 0, 255]);

        let smoke = by_name("MI_Smoke");
        assert_eq!(smoke["alphaMode"], "BLEND");
        assert_eq!(pixel(&smoke["pbrMetallicRoughness"]["baseColorTexture"])[3], 0, "the same map, see-through");
        let finish: Finish = serde_json::from_value(smoke["extras"][Finish::KEY].clone()).unwrap();
        assert_eq!(finish.glow.map(f32::round), [4.0, 1.0, 0.0]);
        assert!(by_name("Other").get("extras").is_none(), "a slot with no material stays as it was");
        assert_eq!(by_name("MI_Lost")["extras"][hoard_render::UNKNOWN], true, "one nobody knows is marked so");
    }
}
