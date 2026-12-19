//! PBR texture sets as materials. Textures in one folder whose names differ only by a map type (and maybe a
//! resolution or file format) are one material: `Rock_BaseColor.png`, `Rock_Normal.png` and `Rock_Roughness.png`
//! become "Rock". The material is an asset of its own (kind `material`, ext `material`) at `<folder>/<name>.material`,
//! whose file is a small JSON list of its maps, with a sphere rendered from the maps as its thumbnail. Its maps
//! are linked to it as textures, so a download of the material brings them all, and they're listed in
//! `material_maps` with their role, which keeps them out of the grid (they count as supporting files).
//!
//! The same set at several resolutions (`Rock_2K_Color.jpg`, `Rock_4K_Color.jpg`, or `Rock_2K/…` and `Rock_4K/…`
//! folders) is one material with each map in several sizes.
//!
//! A store's JSON beside the maps (a Megascans `<id>.json`) names the material, says what each listed map is where
//! the file name doesn't, and gives a surface's real size and height, which the material's facts carry.
//!
//! A Unity material (`.mat`, text or binary) is read into one: its textures found through the GUIDs their `.meta`
//! files give them, and its color, metal, smoothness, glow, cutout and tiling kept as the material's look, which
//! its thumbnail and the 3D viewer draw it with. The `.mat` goes behind the material as its source file, and a
//! set found by name that shares a map with it gives way to it. One whose textures' names don't say which is its color is read by its Shader Graph's
//! wiring, and painted (see [`shader_graph`]).
//!
//! A set of textures converted from Unreal packages is drawn as Unreal reads them: sRGB or not, its normal map DirectX
//! style, and cut out or see-through where the Unreal materials using its color map are. Textures not named as a set are one
//! when an Unreal material is wired to them (see [`unreal`]). One that mixes its color from several textures gets maps
//! painted for it (see [`paint`]). A model exported from Unreal wears them, each slot drawn
//! the way the Unreal material in it draws them.
//!
//! A model's material that has no texture and only a gray for a color takes the set named after it, or a lone texture,
//! which is then made a material too.
//!
//! A Wavefront material (`newmtl` in an OBJ's `.mtl`) with a color and no maps (as SketchUp exports them) is one too, a
//! swatch, worn by the OBJs whose `.mtl` defines it; the same name and color in several `.mtl` files of a folder is
//! one material. The `.mtl` itself is drawn as its materials side by side.
//!
//! Detection runs after a pack is ingested or re-tagged, and as a `materials` job for packs from before it existed.

mod engines;
mod models;
mod names;
mod paint;
mod prefabs;
mod shader_graph;
mod unreal;

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use anyhow::Result;
use hoard_core::{AssetKind, MaterialInfo, MaterialLook, MaterialMap, PaintedMap, TagSource};
use rusqlite::{Connection, OptionalExtension, params};
use tokio::runtime::Handle;

use crate::blobs::StoredBlob;
use crate::sidecar::Sidecar;
use crate::tagger::{self, TagSet};
use crate::{AppState, db, links};
use engines::{draw_mtls, mtl_materials, prefer_engines, unity_materials};
pub(crate) use models::fetch_model;
use models::{
    Named, UnrealSlots, dress_models, link_models, link_unreal_slots, mark_owned, named_slots, read_bare_slots,
    read_material_names, recolor_stls, redraw_glass, unreal_slots,
};
pub(crate) use models::{Outfit, outfit};
pub(crate) use names::{ALL_ROLES, Role, parse_map, role_of_property};
use names::{Candidate, Found, dir_of, find, role_of_word};
pub(crate) use paint::painted;

/// A material made from texture maps, as SQL over an asset `a`.
pub(crate) const IS_MATERIAL: &str = "(a.ext = 'material' AND json_extract(a.meta, '$.material_maps') IS NOT NULL)";

/// A map painted for a material.
type PaintedBlob = (Role, StoredBlob);

/// A material ready to write: its file and thumbnail are stored.
struct Made {
    found: Found,
    descriptor: StoredBlob,
    thumb: Option<StoredBlob>,
    /// The maps painted for it, when they're new.
    painted: Vec<PaintedBlob>,
    physical_size: Option<[f32; 2]>,
    displacement: Option<f32>,
}

#[derive(Debug)]
struct Texture {
    id: String,
    path: String,
    hash: String,
    thumb: Option<String>,
    size_px: Option<u32>,
    alpha: bool,
    /// The Unreal package it was converted from, and which way Unreal reads it as a normal map.
    package: Option<String>,
    unreal_normal: Option<Role>,
    /// Whether Unreal reads it as sRGB.
    srgb: Option<bool>,
}

/// What the store's JSON files of the pack say each texture is (see [`Candidate::listed`]).
fn listed_roles<'a>(textures: &[Texture], sidecars: &'a [Sidecar]) -> Vec<Option<(Role, &'a str)>> {
    textures
        .iter()
        .map(|t| {
            sidecars.iter().find_map(|s| {
                let role = role_of_word(&s.listed_map(&t.path)?.kind)?;
                Some((role, s.id.as_deref().unwrap_or(s.title.as_str())))
            })
        })
        .collect()
}

/// The store's JSON that speaks for a material: the one listing its maps, or else the only one in its folder.
fn sidecar_of<'a>(sidecars: &'a [Sidecar], textures: &[Texture], f: &Found) -> Option<&'a Sidecar> {
    let listing = sidecars.iter().find(|s| f.maps.iter().any(|(i, ..)| s.listed_map(&textures[*i].path).is_some()));
    listing.or_else(|| {
        let dir = dir_of(&f.path);
        let mut beside = sidecars.iter().filter(|s| dir_of(&s.path) == dir);
        match (beside.next(), beside.next()) {
            (Some(s), None) => Some(s),
            _ => None,
        }
    })
}

/// Name materials after the store's file beside them: `<name>.json`, or else the only one in their folder that's
/// about one asset (it has the asset's id, as Megascans' `<id>.json` does).
fn name_from_sidecars(sidecars: &[Sidecar], found: &mut [Found]) {
    for f in found {
        let json = format!("{}.json", f.path.strip_suffix(".material").unwrap_or(&f.path)).to_lowercase();
        let dir = dir_of(&f.path).to_lowercase();
        let mut beside = sidecars.iter().filter(|s| s.id.is_some() && dir_of(&s.path).to_lowercase() == dir);
        let only = match (beside.next(), beside.next()) {
            (Some(s), None) => Some(s),
            _ => None,
        };
        if let Some(s) = sidecars.iter().find(|s| s.path.to_lowercase() == json).or(only) {
            f.name.clone_from(&s.title);
        }
    }
}

/// Find the pack's materials and bring the library in line: new ones added, changed ones updated (keeping their
/// id, tags people gave them and collections), ones whose maps are gone removed; then the thumbnails of models that
/// wear one redrawn with it on, turned as the pack's models are. Returns how many materials it has.
pub(crate) fn detect_pack(state: &AppState, rt: &Handle, conn: &mut Connection, pack_id: &str) -> Result<usize> {
    let facing = db::pack_facing(conn, pack_id)?;
    crate::meshes::facing(facing, || detect_turned(state, rt, conn, pack_id))
}

fn detect_turned(state: &AppState, rt: &Handle, conn: &mut Connection, pack_id: &str) -> Result<usize> {
    // First, so materials take their color map's AI tags.
    if let Err(e) = crate::provenance::backfill(state, rt, conn, pack_id) {
        tracing::warn!(pack = pack_id, error = %format!("{e:#}"), "could not read images' provenance");
    }
    let n = find_materials(state, rt, conn, pack_id)?;
    match crate::atlas::detect_pack(state, rt, conn, pack_id) {
        Ok(0) => {}
        Ok(atlases) => tracing::info!(pack = pack_id, atlases, "sprite atlases found"),
        Err(e) => tracing::warn!(pack = pack_id, error = %format!("{e:#}"), "could not read sprite atlases"),
    }
    match crate::alternates::detect_pack(conn, pack_id) {
        Ok(0) => {}
        Ok(assets) => tracing::info!(pack = pack_id, assets, "assets in several formats found"),
        Err(e) => tracing::warn!(pack = pack_id, error = %format!("{e:#}"), "could not find assets in several formats"),
    }
    // After the formats, so a song has each recording once.
    crate::songs::detect_logged(state, rt, conn, pack_id);
    // Before dressing, which then redraws the dressed ones among them.
    if let Err(e) = redraw_glass(state, rt, conn, pack_id) {
        tracing::warn!(pack = pack_id, error = %format!("{e:#}"), "could not redraw thumbnails of models with glass");
    }
    if let Err(e) = dress_models(state, rt, conn, pack_id) {
        tracing::warn!(pack = pack_id, error = %format!("{e:#}"), "could not put materials on model thumbnails");
    }
    if let Err(e) = models::tag_unknown_materials(conn, pack_id) {
        tracing::warn!(pack = pack_id, error = %format!("{e:#}"), "could not tag models with materials nobody knows");
    }
    if let Err(e) = recolor_stls(state, rt, conn, pack_id) {
        tracing::warn!(pack = pack_id, error = %format!("{e:#}"), "could not redraw STL thumbnails in color");
    }
    Ok(n)
}

impl Made {
    /// The material's facts, as its asset's `meta`.
    fn meta(&self) -> serde_json::Value {
        let f = &self.found;
        let mut roles: BTreeSet<&str> = f.maps.iter().map(|(_, r, _)| r.as_str()).collect();
        if f.coat.is_some() {
            roles.extend([Role::BaseColor, Role::Orm].map(Role::as_str));
        }
        if f.coat.as_ref().is_some_and(|c| c.glow.is_some()) {
            roles.insert(Role::Emissive.as_str());
        }
        let mut resolutions: Vec<&str> = f.maps.iter().filter_map(|(_, _, r)| r.as_deref()).collect();
        resolutions.sort_by_key(|r| std::cmp::Reverse(res_px(r)));
        resolutions.dedup();
        let mut meta = serde_json::json!({ "material_maps": f.maps.len(), "roles": roles, "resolutions": resolutions });
        if f.coat.is_some() {
            meta["painted"] = true.into();
        }
        if let Some(look) = &f.look {
            meta["look"] = serde_json::to_value(look).unwrap_or_default();
        }
        if let Some(size) = self.physical_size {
            meta["physical_size"] = serde_json::json!(size);
        }
        if let Some(d) = self.displacement {
            meta["displacement"] = serde_json::json!(d);
        }
        meta
    }
}

/// A material's file: its maps by role, and a tiling surface's real size for an engine to scale its UVs by.
fn descriptor(
    f: &Found,
    textures: &[Texture],
    dir: &str,
    physical_size: Option<[f32; 2]>,
    displacement: Option<f32>,
) -> serde_json::Value {
    let mut descriptor = serde_json::json!({
        "hoard_material": 1,
        "name": f.name,
        "maps": f.maps.iter().map(|(i, role, res)| serde_json::json!({
            "role": role.as_str(),
            "file": db::strip_dir(&textures[*i].path, dir),
            "resolution": res,
            "hash": textures[*i].hash,
        })).collect::<Vec<_>>(),
    });
    for (n, (i, ..)) in f.maps.iter().enumerate() {
        if let Some(srgb) = textures[*i].srgb {
            descriptor["maps"][n]["srgb"] = serde_json::json!(srgb);
        }
    }
    if let Some(size) = physical_size {
        descriptor["physical_size_m"] = serde_json::json!(size);
    }
    if let Some(d) = displacement {
        descriptor["displacement_m"] = serde_json::json!(d);
    }
    if let Some(look) = &f.look {
        descriptor["look"] = serde_json::to_value(look).unwrap_or_default();
    }
    if let Some(coat) = &f.coat {
        descriptor["painted"] = coat.json(textures, dir);
    }
    if let Some((_, source)) = f.sources.first() {
        descriptor["source"] = serde_json::json!(db::strip_dir(source, dir));
    }
    descriptor
}

/// The pack's `.material` assets by path: the ID, the descriptor's hash, whether it has a thumbnail (and the maps painted for
/// it, if it's to have any), and whether Hoard made it.
fn existing_materials(conn: &Connection, pack_id: &str) -> Result<HashMap<String, (String, String, bool, bool)>> {
    let mut stmt = conn.prepare(&format!(
        "SELECT a.path, a.id, a.blob_hash,
                a.thumb_hash IS NOT NULL AND (NOT COALESCE(json_extract(a.meta, '$.painted'), 0)
                  OR EXISTS (SELECT 1 FROM derivatives d WHERE d.asset_id = a.id AND d.kind LIKE 'painted-%')),
                {IS_MATERIAL}
           FROM assets a WHERE a.pack_id = ?1 AND a.ext = 'material'"
    ))?;
    let rows = stmt.query_map([pack_id], |r| Ok((r.get(0)?, (r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?))))?;
    Ok(rows.collect::<rusqlite::Result<_>>()?)
}

/// The materials in a pack's textures, made into assets, and the models that use them linked.
fn find_materials(state: &AppState, rt: &Handle, conn: &mut Connection, pack_id: &str) -> Result<usize> {
    crate::issues::clear(
        conn,
        &[crate::issues::MATERIALS, crate::issues::MATERIAL_THUMB],
        crate::issues::At::pack(pack_id),
    );
    let textures = pack_textures(conn, pack_id)?;
    let sidecars = rt.block_on(crate::sidecar::pack_sidecars(state, pack_id))?;
    let listed = listed_roles(&textures, &sidecars);
    let candidates: Vec<Candidate<'_>> = textures
        .iter()
        .zip(&listed)
        .map(|(t, l)| Candidate { path: &t.path, size_px: t.size_px, listed: *l, unreal_normal: t.unreal_normal })
        .collect();
    let mut found = find(&candidates);
    name_from_sidecars(&sidecars, &mut found);
    let wears = unreal::add_looks(state, rt, conn, pack_id, &textures, &mut found)?;
    let unity = unity_materials(state, rt, conn, pack_id, &textures)?;
    // What Unity draws a model with when its file names a material nobody made.
    let prefabs = if unity.is_empty() {
        prefabs::PrefabWear::default()
    } else {
        prefabs::wear(state, rt, conn, pack_id).unwrap_or_else(|e| {
            tracing::warn!(pack = pack_id, error = %format!("{e:#}"), "could not read prefabs' materials");
            prefabs::PrefabWear::default()
        })
    };
    if (!unity.is_empty() || !wears.is_empty())
        && let Err(e) = read_material_names(state, rt, conn, pack_id)
    {
        tracing::warn!(pack = pack_id, error = %format!("{e:#}"), "could not read models' material names");
    }
    let mut found = prefer_engines(found, unity, mtl_materials(state, rt, conn, pack_id)?);
    if let Err(e) = read_bare_slots(state, rt, conn, pack_id, &textures) {
        tracing::warn!(pack = pack_id, error = %format!("{e:#}"), "could not read which of models' materials are bare");
    }
    let named = named_slots(conn, pack_id, &textures, &mut found)?;
    if let Err(e) = draw_mtls(state, rt, conn, pack_id, &textures) {
        tracing::warn!(pack = pack_id, error = %format!("{e:#}"), "could not draw MTL files");
    }
    // Matched before anything is written.
    let slotted = unreal_slots(conn, pack_id, &wears)?;
    let existing = existing_materials(conn, pack_id)?;

    // Files and thumbnails first, outside any transaction.
    let mut made = Vec::new();
    for f in found {
        let dir = dir_of(&f.path).to_owned();
        let real = sidecar_of(&sidecars, &textures, &f);
        let physical_size = real.and_then(|s| s.physical_size).map(|(w, h)| [w, h]);
        let displacement = real.and_then(|s| s.displacement);
        let descriptor = descriptor(&f, &textures, &dir, physical_size, displacement);
        let bytes = serde_json::to_vec_pretty(&descriptor)?;
        let hash = blake3::hash(&bytes).to_hex().to_string();
        match existing.get(&f.path) {
            // A real file of that name: leave it be.
            Some((_, _, _, false)) => continue,
            // Unchanged since last time: nothing to remake.
            Some((_, old, true, true)) if *old == hash => {
                made.push(Made {
                    found: f,
                    descriptor: StoredBlob { hash, size: bytes.len() as u64 },
                    thumb: None,
                    painted: Vec::new(),
                    physical_size,
                    displacement,
                });
                continue;
            }
            _ => {}
        }
        let descriptor = rt.block_on(state.blobs.put_bytes(bytes, AssetKind::Material))?;
        let (thumb, painted) = draw(state, rt, conn, pack_id, &textures, &f)?;
        made.push(Made { found: f, descriptor, thumb, painted, physical_size, displacement });
    }

    let now = db::now();
    let were_maps = crate::naming::maps_of_pack(conn, pack_id)?;
    // A big pack has thousands: in slices, so nobody else waits seconds to write meanwhile.
    let mut slices = db::Slices::new(conn, "materials::mod::find_materials");
    let mut kept = HashSet::new();
    let mut ids: HashMap<&str, String> = HashMap::new();
    let mut repainted: HashSet<String> = HashSet::new();
    // Its statements are cached, as they run for each material and compiling the ones on the assets table costs more
    // than running them.
    for m in &made {
        let tx = slices.tx()?;
        let f = &m.found;
        let id = existing.get(&f.path).map_or_else(|| uuid::Uuid::now_v7().to_string(), |(id, ..)| id.clone());
        kept.insert(id.clone());
        ids.insert(&f.path, id.clone());
        for b in [Some(&m.descriptor), m.thumb.as_ref()].into_iter().flatten().chain(m.painted.iter().map(|(_, b)| b)) {
            tx.prepare_cached(
                "INSERT INTO blobs (hash, size, created_at) VALUES (?1, ?2, ?3) ON CONFLICT (hash) DO NOTHING",
            )?
            .execute(params![b.hash, b.size as i64, now])?;
        }
        let meta = m.meta();
        let tags = material_tags(tx, &textures, f)?;
        let category = tagger::categorize(AssetKind::Material, &tags);
        tx.prepare_cached(
            "INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, category, meta, words, thumb_hash,
                                 created_at, updated_at)
             VALUES (?1, ?2, ?3, ?4, ?5, 'material', 'material', ?6, ?7, ?8, ?9, ?10, ?10)
             ON CONFLICT (pack_id, path) DO UPDATE SET
                 blob_hash = excluded.blob_hash, meta = excluded.meta, words = excluded.words,
                 thumb_hash = COALESCE(excluded.thumb_hash, thumb_hash), updated_at = excluded.updated_at,
                 name = CASE WHEN human_edited THEN name ELSE excluded.name END,
                 category = CASE WHEN human_edited THEN category ELSE excluded.category END",
        )?
        .execute(params![
            id,
            pack_id,
            m.descriptor.hash,
            f.path,
            f.name,
            category,
            meta.to_string(),
            format!("{} material pbr{}", tagger::fts_words(&f.path), engine_words(f)),
            m.thumb.as_ref().map(|t| t.hash.clone()),
            now,
        ])?;
        // Drawn anew, so its turning sphere is too, when next asked for.
        if m.thumb.is_some() {
            tx.prepare_cached("DELETE FROM derivatives WHERE asset_id = ?1 AND kind LIKE 'as:turntable-sphere.%'")?
                .execute([&id])?;
        }
        if !m.painted.is_empty() || f.coat.is_none() {
            tx.prepare_cached("DELETE FROM derivatives WHERE asset_id = ?1 AND kind LIKE 'painted-%'")?
                .execute([&id])?;
        }
        for (role, b) in &m.painted {
            tx.prepare_cached(
                "INSERT INTO derivatives (asset_id, kind, blob_hash, created_at) VALUES (?1, ?2, ?3, ?4)",
            )?
            .execute(params![id, paint::kind(*role), b.hash, now])?;
            repainted.insert(id.clone());
        }
        // A reviewed asset keeps the rule tags it was reviewed with.
        tx.prepare_cached(
            "DELETE FROM asset_tags WHERE asset_id = ?1 AND (source = 'meta' OR source = 'rule' AND NOT EXISTS
               (SELECT 1 FROM assets WHERE id = ?1 AND reviewed_at IS NOT NULL))",
        )?
        .execute([&id])?;
        for s in tags.into_vec() {
            db::upsert_tag(tx, &id, &s.tag, s.source, s.confidence)?;
        }
        db::reindex_asset(tx, &id)?;
        link_textures(tx, &id, &textures, f)?;
        link_source(tx, &id, f)?;
    }
    // Materials whose maps are gone (or no longer form a set).
    for (id, _, _, synthetic) in existing.values() {
        if *synthetic && !kept.contains(id) {
            slices.tx()?.execute("DELETE FROM assets WHERE id = ?1", [id])?;
        }
    }
    let named = named.with_ids(&ids);
    tie_up(&mut slices, pack_id, &were_maps, &slotted, &prefabs, &named, &ids, &repainted)?;
    slices.commit()?;
    links::assign_families(conn, pack_id)?;
    Ok(made.len())
}

/// A material's thumbnail and the maps painted for it, kept in the cache. One that can't be made is an issue.
fn draw(
    state: &AppState,
    rt: &Handle,
    conn: &Connection,
    pack_id: &str,
    textures: &[Texture],
    f: &Found,
) -> Result<(Option<StoredBlob>, Vec<PaintedBlob>)> {
    let failed = |e: &anyhow::Error, what: &str| {
        tracing::warn!(material = %f.path, error = %format!("{e:#}"), "{what}");
        let at = crate::issues::At::file(pack_id, &f.path);
        crate::issues::note(conn, crate::issues::MATERIAL_THUMB, at, &format!("{e:#}"));
    };
    let coat = match &f.coat {
        Some(c) => c.paint(state, rt, textures).unwrap_or_else(|e| {
            failed(&e, "material not painted");
            Vec::new()
        }),
        None => Vec::new(),
    };
    let mut painted = Vec::new();
    for (role, img) in &coat {
        let mut png = std::io::Cursor::new(Vec::new());
        img.write_to(&mut png, image::ImageFormat::Png)?;
        painted.push((*role, rt.block_on(state.blobs.put_cache_bytes(png.into_inner()))?));
    }
    let thumb = match render_thumb(state, rt, textures, f, coat) {
        Ok(png) => png.map(|png| rt.block_on(state.blobs.put_cache_bytes(png))).transpose()?,
        Err(e) => {
            failed(&e, "no material thumbnail");
            None
        }
    };
    Ok((thumb, painted))
}

/// A material's maps, by role, and the textures that come with it.
fn link_textures(tx: &Connection, id: &str, textures: &[Texture], f: &Found) -> Result<()> {
    tx.prepare_cached("DELETE FROM material_maps WHERE material_id = ?1")?.execute([id])?;
    tx.prepare_cached("DELETE FROM asset_links WHERE from_id = ?1 AND rel = 'texture'")?.execute([id])?;
    for (i, role, res) in &f.maps {
        let t = &textures[*i].id;
        tx.prepare_cached(
            "INSERT INTO material_maps (material_id, texture_id, role, resolution) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT DO NOTHING",
        )?
        .execute(params![id, t, role.as_str(), res])?;
        tx.prepare_cached(
            "INSERT INTO asset_links (from_id, to_id, rel) VALUES (?1, ?2, 'texture') ON CONFLICT DO NOTHING",
        )?
        .execute(params![id, t])?;
    }
    // What it's painted from comes with it too.
    for i in f.coat.iter().flat_map(paint::Coat::textures) {
        tx.prepare_cached(
            "INSERT INTO asset_links (from_id, to_id, rel) VALUES (?1, ?2, 'texture') ON CONFLICT DO NOTHING",
        )?
        .execute(params![id, textures[i].id])?;
    }
    Ok(())
}

/// The pack's textures, by path.
fn pack_textures(conn: &Connection, pack_id: &str) -> Result<Vec<Texture>> {
    let mut stmt = conn.prepare(
        "SELECT a.id, a.path, a.blob_hash, a.thumb_hash,
                MAX(COALESCE(json_extract(a.meta, '$.width'), 0), COALESCE(json_extract(a.meta, '$.height'), 0)),
                COALESCE(json_extract(a.meta, '$.alpha'), 0), o.path, json_extract(a.meta, '$.ue_flip_green'),
                json_extract(a.meta, '$.ue_srgb')
         FROM assets a LEFT JOIN asset_origin o ON o.asset_id = a.id AND o.class = 'Texture2D'
         WHERE a.pack_id = ?1 AND a.kind = 'texture' ORDER BY a.path",
    )?;
    let textures = stmt
        .query_map([pack_id], |r| {
            let package: Option<String> = r.get(6)?;
            // Unreal's normal maps are DirectX style, unless it's told to turn their green over.
            let flipped = r.get::<_, Option<bool>>(7)?.unwrap_or(false);
            let unreal_normal = package.as_ref().map(|_| if flipped { Role::Normal } else { Role::NormalDx });
            Ok(Texture {
                id: r.get(0)?,
                path: r.get(1)?,
                hash: r.get(2)?,
                thumb: r.get(3)?,
                size_px: r.get::<_, Option<i64>>(4)?.and_then(|n| u32::try_from(n).ok()).filter(|&n| n > 0),
                alpha: r.get(5)?,
                package,
                unreal_normal,
                srgb: r.get(8)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(textures)
}

/// Search words for where a material was read from.
fn engine_words(f: &Found) -> &'static str {
    match f.sources.first().map(|(_, p)| p.rsplit('.').next().unwrap_or("").to_ascii_lowercase()).as_deref() {
        Some("mat") => " unity",
        Some("mtl") => " mtl swatch color",
        _ => "",
    }
}

/// The engine's materials a material was read from go behind it.
fn link_source(tx: &Connection, id: &str, f: &Found) -> Result<()> {
    // Looks each linked file up: `IN` the library's engine materials went through every file in it, for each material.
    tx.prepare_cached(
        "DELETE FROM asset_links WHERE from_id = ?1 AND rel = 'sidecar'
           AND (SELECT ext FROM assets WHERE id = asset_links.to_id) IN ('mat', 'mtl')",
    )?
    .execute([id])?;
    for (source, _) in &f.sources {
        tx.prepare_cached(
            "INSERT INTO asset_links (from_id, to_id, rel) VALUES (?1, ?2, 'sidecar') ON CONFLICT DO NOTHING",
        )?
        .execute(params![id, source])?;
    }
    Ok(())
}

/// Once a pack's materials are in: name their maps, put the materials on the models, and group the pack's files.
/// Each step is its own transaction.
#[expect(clippy::too_many_arguments, reason = "what each step found, put in together")]
fn tie_up(
    slices: &mut db::Slices<'_>,
    pack_id: &str,
    were_maps: &[(String, String)],
    slotted: &UnrealSlots,
    prefabs: &prefabs::PrefabWear,
    named: &Named,
    ids: &HashMap<&str, String>,
    repainted: &HashSet<String>,
) -> Result<()> {
    // Each over the whole pack, named for itself: one held the database over five seconds, and which wasn't known.
    slices.step("materials::rename_maps")?;
    crate::naming::rename_maps(slices.tx()?, pack_id, were_maps)?;
    slices.step("materials::link_models")?;
    link_models(slices.tx()?, pack_id, &slotted.worn, prefabs, named)?;
    slices.step("materials::link_unreal_slots")?;
    link_unreal_slots(slices, pack_id, slotted, ids, repainted)?;
    slices.step("materials::mark_owned")?;
    mark_owned(slices.tx()?, pack_id)?;
    Ok(())
}

/// Puts `thumb` in place of an asset's server thumbnail, its meta becoming `meta_sql` (`?2` is the new thumbnail's
/// hash), and one a browser drew missing textures. A browser may have sent a whole one meanwhile: that one stays, and
/// this returns false.
fn replace_thumb(
    state: &AppState,
    rt: &Handle,
    conn: &Connection,
    id: &str,
    thumb: Vec<u8>,
    meta_sql: &str,
) -> Result<bool> {
    let stored = rt.block_on(state.blobs.put_cache_bytes(thumb))?;
    let old: Option<String> = conn.query_row("SELECT thumb_hash FROM assets WHERE id = ?1", [id], |r| r.get(0))?;
    conn.execute(
        "INSERT INTO blobs (hash, size, created_at) VALUES (?1, ?2, ?3) ON CONFLICT (hash) DO NOTHING",
        params![stored.hash, stored.size as i64, db::now()],
    )?;
    let n = conn.execute(
        &format!(
            "UPDATE assets SET thumb_hash = ?2, thumb_source = NULL, meta = {meta_sql}
              WHERE id = ?1 AND (thumb_source IS NULL OR thumb_source = 'browser-partial')"
        ),
        params![id, stored.hash],
    )?;
    if n > 0
        && let Some(old) = old.filter(|o| *o != stored.hash)
    {
        let size: Option<i64> =
            conn.query_row("SELECT size FROM blobs WHERE hash = ?1", [&old], |r| r.get(0)).optional()?;
        if let Some(size) = size {
            rt.block_on(crate::jobs::delete_unused(state, vec![(old, size)])).ok();
        }
    }
    Ok(n > 0)
}

/// `8K` → 8192, for sorting.
fn res_px(r: &str) -> u32 {
    r.strip_suffix('K').and_then(|n| n.parse::<u32>().ok()).map_or_else(|| r.parse().unwrap_or(0), |k| k * 1024)
}

/// A material's tags: what its color map (or first map) was tagged with, less what only describes a single file
/// (its map type, format, size or shape), plus the sizes it comes in.
fn material_tags(tx: &Connection, textures: &[Texture], f: &Found) -> Result<TagSet> {
    const DROP_PREFIX: &[&str] = &["map:", "set:", "format:", "depth:", "res:"];
    const DROP: &[&str] = &["pot", "square", "alpha", "spritesheet", "frames", "hdr", "hdri", "sky", "layered"];
    let lead = f.maps.iter().find(|(_, r, _)| *r == Role::BaseColor).or(f.maps.first());
    let mut stmt = tx.prepare_cached("SELECT tag, source, confidence FROM asset_tags WHERE asset_id = ?1")?;
    let rows: Vec<(String, String, f64)> = match lead {
        Some(lead) => stmt
            .query_map([&textures[lead.0].id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
            .collect::<rusqlite::Result<_>>()?,
        None => Vec::new(),
    };
    let mut tags = TagSet::default();
    for (tag, source, confidence) in rows {
        if DROP_PREFIX.iter().any(|p| tag.starts_with(p)) || DROP.contains(&tag.as_str()) {
            continue;
        }
        let source = match TagSource::parse(&source) {
            TagSource::Human => TagSource::Rule,
            s => s,
        };
        tags.add(&tag, source, confidence as f32);
    }
    for (_, _, res) in &f.maps {
        if let Some(px) = res.as_deref().map(res_px).filter(|&p| p > 0) {
            let bucket = match px {
                0..=256 => "res:256",
                257..=512 => "res:512",
                513..=1024 => "res:1k",
                1025..=2048 => "res:2k",
                2049..=4096 => "res:4k",
                _ => "res:8k+",
            };
            tags.add(bucket, TagSource::Meta, 1.0);
        }
    }
    tagger::vocab_tags(&f.path, AssetKind::Material, &mut tags);
    tags.add("pbr", TagSource::Rule, 0.9);
    Ok(tags)
}

/// Shade a sphere from the maps (see [`reads_whole`]), those `painted` for it first. None when there's nothing to shade it
/// with.
fn render_thumb(
    state: &AppState,
    rt: &Handle,
    textures: &[Texture],
    f: &Found,
    painted: Vec<(Role, image::RgbaImage)>,
) -> Result<Option<Vec<u8>>> {
    sphere(state, rt, textures, f, painted, crate::analyze::thumb_size())?
        .map(|img| crate::analyze::thumb_bytes(&img, false))
        .transpose()
}

/// [`render_thumb`]'s sphere, `size` pixels square.
fn sphere(
    state: &AppState,
    rt: &Handle,
    textures: &[Texture],
    f: &Found,
    painted: Vec<(Role, image::RgbaImage)>,
    size: u32,
) -> Result<Option<image::RgbaImage>> {
    use hoard_render::sphere::render_sphere;
    // The first map of each role that has a thumbnail (they're ordered largest first).
    let cut = by_alpha(f.look.as_ref());
    let mut by_role: HashMap<Role, image::RgbaImage> =
        painted.into_iter().map(|(role, img)| (role, as_read(img, role, None, cut))).collect();
    for (i, role, _) in &f.maps {
        if by_role.contains_key(role) {
            continue;
        }
        let t = &textures[*i];
        let Some(thumb) = &t.thumb else { continue };
        let ext = t.path.rsplit('.').next().unwrap_or_default();
        let hash = if reads_whole(*role, ext, t.size_px) { &t.hash } else { thumb };
        let bytes = rt.block_on(state.blobs.read_all(hash))?;
        match image::load_from_memory(&bytes) {
            Ok(img) => {
                by_role.insert(*role, as_read(img.to_rgba8(), *role, textures[*i].srgb, cut));
            }
            Err(e) => tracing::debug!(map = %textures[*i].path, error = %e, "unreadable map thumbnail"),
        }
    }
    Ok(sphere_maps(by_role, f.look.as_ref()).map(|maps| render_sphere(&maps, size)))
}

/// The size a map read whole is drawn at: about a pixel of it for each the sphere is worked out at.
const DETAIL_PX: u32 = 512;
/// The same for a map on a model, which shows more of it at once: as big as the renderer takes one.
const MODEL_PX: u32 = 1024;

/// Whether a sphere is drawn from a map's own file rather than its thumbnail, which is too small for fine detail (a
/// weave, a carving, the grain of wood): the color and normal maps are, as that's where it shows. The other maps do well
/// enough by their thumbnails, as does one so big that it's slow to read.
pub(crate) fn reads_whole(role: Role, ext: &str, px: Option<u32>) -> bool {
    matches!(role, Role::BaseColor | Role::Normal | Role::NormalDx)
        && px.is_some_and(|px| px <= 4096)
        && ["png", "jpg", "jpeg"].iter().any(|e| ext.eq_ignore_ascii_case(e))
}

/// `img` scaled to `w` by `h`. With `by_opacity`, weighted by how solid each pixel is where some are see-through, as
/// a picture's thumbnail is: the color clear pixels hold doesn't darken the cut-out shapes beside them. Where it comes
/// out wholly clear it keeps the color scaled as it is, as that may be what the map is for: a metal map's smoothness, or
/// a color map's, in its alpha is 0 where it's rough, and weighting made the metal and the color there black.
pub(crate) fn shrink(img: &image::RgbaImage, w: u32, h: u32, by_opacity: bool) -> image::RgbaImage {
    use image::imageops::FilterType::Triangle;
    let plain = image::imageops::resize(img, w, h, Triangle);
    if !by_opacity || img.pixels().all(|p| p[3] == 255) {
        return plain;
    }
    // By hand, not through the image crate's own conversions, which take floats as linear and bytes as sRGB.
    let weighted = image::ImageBuffer::from_fn(img.width(), img.height(), |x, y| {
        let p = img.get_pixel(x, y).0.map(|c| f32::from(c) / 255.0);
        image::Rgba([p[0] * p[3], p[1] * p[3], p[2] * p[3], p[3]])
    });
    let small: image::Rgba32FImage = image::imageops::resize(&weighted, w, h, Triangle);
    #[expect(clippy::cast_possible_truncation, clippy::cast_sign_loss, reason = "clamped to 0 to 255 first")]
    let byte = |v: f32| (v.clamp(0.0, 1.0) * 255.0).round() as u8;
    image::RgbaImage::from_fn(w, h, |x, y| {
        let p = small.get_pixel(x, y).0;
        let solid = p[3];
        if byte(solid) == 0 {
            return *plain.get_pixel(x, y);
        }
        let un = |c: f32| c / solid;
        image::Rgba([byte(un(p[0])), byte(un(p[1])), byte(un(p[2])), byte(solid)])
    })
}

/// Whether a material is cut out or see-through by its color's alpha, so its color map is shrunk weighted by it. In
/// one that's solid the alpha is something else (smoothness, often) or nothing.
pub(crate) fn by_alpha(look: Option<&MaterialLook>) -> bool {
    look.is_some_and(|l| matches!(l.alpha_mode.as_deref(), Some("mask" | "blend")))
}

/// A map as [`hoard_render::sphere`] takes one of its role (color as sRGB, the rest linear), where the engine it came
/// from reads it the other way. Normal maps are never sRGB.
fn as_read(img: image::RgbaImage, role: Role, srgb: Option<bool>, cut: bool) -> image::RgbaImage {
    as_read_at(img, role, srgb, DETAIL_PX, cut)
}

/// [`as_read`], at most `most` pixels across. `cut`: the material is cut out or see-through by its color's alpha
/// ([`by_alpha`]), so a color map is shrunk weighted by it; every other map is shrunk as it is.
fn as_read_at(mut img: image::RgbaImage, role: Role, srgb: Option<bool>, most: u32, cut: bool) -> image::RgbaImage {
    let (w, h) = img.dimensions();
    if w.max(h) > most {
        let to = |v: u32| (v * most / w.max(h)).max(1);
        img = shrink(&img, to(w), to(h), cut && role == Role::BaseColor);
    }
    let color = matches!(role, Role::BaseColor | Role::Emissive);
    if let Some(srgb) = srgb.filter(|s| *s != color && !matches!(role, Role::Normal | Role::NormalDx)) {
        hoard_render::sphere::recode(&mut img, !srgb);
    }
    img
}

/// The maps a sphere is shaded with: the first image of each role, and how an engine's material says to draw them.
/// None when there's nothing to shade it with.
fn sphere_maps(
    mut by_role: HashMap<Role, image::RgbaImage>,
    look: Option<&MaterialLook>,
) -> Option<hoard_render::sphere::Maps> {
    use hoard_render::sphere::{Alpha, Factors, Maps, Packed};
    if by_role.is_empty() && look.is_none() {
        return None;
    }
    let factors = look.map_or_else(Factors::default, |l| Factors {
        base_color: l.base_color,
        metallic: l.metallic,
        roughness: l.roughness,
        roughness_scale: l.roughness_scale.unwrap_or(1.0),
        specular: l.specular.unwrap_or(0.5),
        subsurface: l.subsurface,
        subsurface_opacity: l.subsurface_opacity.unwrap_or(1.0),
        emissive: l.emissive,
        alpha: match l.alpha_mode.as_deref() {
            Some("mask") => Alpha::Mask(l.alpha_cutoff.unwrap_or(0.5)),
            Some("blend") => Alpha::Blend,
            _ => Alpha::Opaque,
        },
        double_sided: l.double_sided.unwrap_or(false),
        uv_scale: l.uv_scale.unwrap_or([1.0, 1.0]),
        uv_offset: l.uv_offset.unwrap_or([0.0, 0.0]),
        normal_scale: l.normal_scale.unwrap_or(1.0),
        occlusion_strength: l.occlusion_strength.unwrap_or(1.0),
    });
    // Repeated, a map is drawn smaller: shrunk by as much, its detail evens out instead of flickering.
    for img in by_role.values_mut() {
        let (w, h) = img.dimensions();
        let to = |v: u32, times: f32| ((v as f32 / times.abs().max(1.0)).round() as u32).clamp(1, v.max(1));
        let (nw, nh) = (to(w, factors.uv_scale[0]), to(h, factors.uv_scale[1]));
        if (nw, nh) != (w, h) {
            *img = image::imageops::resize(img, nw, nh, image::imageops::FilterType::Triangle);
        }
    }
    let mut take = |r: Role| by_role.remove(&r);
    let (normal, normal_dx) = match take(Role::Normal) {
        Some(n) => (Some(n), false),
        None => (take(Role::NormalDx), true),
    };
    let (roughness, gloss) = match take(Role::Roughness) {
        Some(r) => (Some(r), false),
        None => (take(Role::Gloss), true),
    };
    let packed = take(Role::Orm)
        .map(|i| (i, Packed::Orm))
        .or_else(|| take(Role::Mra).map(|i| (i, Packed::Mra)))
        .or_else(|| take(Role::Rma).map(|i| (i, Packed::Rma)));
    let maps = Maps {
        base_color: take(Role::BaseColor),
        normal,
        normal_dx,
        roughness,
        gloss,
        metalness: take(Role::Metalness),
        ao: take(Role::Ao),
        cavity: take(Role::Cavity),
        height: take(Role::Height).or_else(|| take(Role::Bump)),
        opacity: take(Role::Opacity),
        emissive: take(Role::Emissive),
        packed,
        factors,
    };
    Some(maps)
}

/// One material with its maps, for an asset's detail.
fn info(conn: &Connection, id: &str) -> Result<Option<MaterialInfo>> {
    let head: Option<(String, String, bool, Option<String>)> = conn
        .query_row("SELECT name, path, thumb_hash IS NOT NULL, meta FROM assets WHERE id = ?1", [id], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
        })
        .optional()?;
    let Some((name, path, has_thumb, meta)) = head else { return Ok(None) };
    let meta: serde_json::Value = meta.and_then(|m| serde_json::from_str(&m).ok()).unwrap_or_default();
    let physical_size = serde_json::from_value::<[f32; 2]>(meta["physical_size"].clone()).ok();
    #[expect(clippy::cast_possible_truncation, reason = "meters, a handful of digits")]
    let displacement = meta["displacement"].as_f64().map(|d| d as f32);
    let mut stmt = conn.prepare_cached(
        "SELECT a.id, a.name, a.path, a.ext, m.role, m.resolution, json_extract(a.meta, '$.width'),
                json_extract(a.meta, '$.height'), a.thumb_hash IS NOT NULL, b.size, json_extract(a.meta, '$.ue_srgb')
         FROM material_maps m JOIN assets a ON a.id = m.texture_id JOIN blobs b ON b.hash = a.blob_hash
         WHERE m.material_id = ?1",
    )?;
    let mut maps: Vec<MaterialMap> = stmt
        .query_map([id], |r| {
            Ok(MaterialMap {
                id: r.get(0)?,
                name: r.get(1)?,
                path: r.get(2)?,
                ext: r.get(3)?,
                role: r.get(4)?,
                resolution: r.get(5)?,
                width: r.get::<_, Option<i64>>(6)?.and_then(|n| u32::try_from(n).ok()),
                height: r.get::<_, Option<i64>>(7)?.and_then(|n| u32::try_from(n).ok()),
                has_thumb: r.get(8)?,
                size: r.get::<_, i64>(9)? as u64,
                srgb: r.get(10)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    let order = |m: &MaterialMap| Role::parse(&m.role).map_or(usize::MAX, |r| r as usize);
    maps.sort_by(|a, b| {
        order(a).cmp(&order(b)).then(b.width.unwrap_or(0).cmp(&a.width.unwrap_or(0))).then(a.path.cmp(&b.path))
    });
    let look = serde_json::from_value::<MaterialLook>(meta["look"].clone()).ok();
    Ok(Some(MaterialInfo {
        id: id.to_owned(),
        name,
        path,
        has_thumb,
        maps,
        painted: painted(conn, id)?
            .into_iter()
            .map(|(role, hash)| PaintedMap { role: role.as_str().to_owned(), rev: hash.chars().take(12).collect() })
            .collect(),
        physical_size,
        displacement,
        look,
        slots: Vec::new(),
        slot_looks: BTreeMap::new(),
    }))
}

/// Fill in an asset's material facts: a material's maps, or the materials a texture is part of or a model uses
/// (through a map it links to, or linked by name).
pub(crate) fn attach(conn: &Connection, asset: &mut hoard_core::Asset) -> Result<()> {
    let is_material = conn
        .query_row(&format!("SELECT {IS_MATERIAL} FROM assets a WHERE a.id = ?1"), [&asset.id], |r| r.get(0))
        .optional()?
        .unwrap_or(false);
    if is_material {
        asset.material = info(conn, &asset.id)?;
        return Ok(());
    }
    let mut stmt = conn.prepare_cached(&format!(
        "SELECT DISTINCT id FROM (
           SELECT m.material_id AS id FROM material_maps m WHERE m.texture_id = ?1
           UNION SELECT m.material_id FROM asset_links l JOIN material_maps m ON m.texture_id = l.to_id
             WHERE l.from_id = ?1
           UNION SELECT l.to_id FROM asset_links l JOIN assets a ON a.id = l.to_id
             WHERE l.from_id = ?1 AND l.rel = 'material' AND {IS_MATERIAL}
         ) LIMIT 16"
    ))?;
    let mut ids: Vec<String> = stmt.query_map([&asset.id], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
    let slots: BTreeMap<String, String> =
        asset.meta.get("material_slots").and_then(|s| serde_json::from_value(s.clone()).ok()).unwrap_or_default();
    let looks: BTreeMap<String, MaterialLook> =
        asset.meta.get("slot_looks").and_then(|s| serde_json::from_value(s.clone()).ok()).unwrap_or_default();
    // However many slots it has, each is drawn.
    for id in slots.values() {
        if !ids.contains(id) {
            ids.push(id.clone());
        }
    }
    for id in ids {
        if let Some(mut m) = info(conn, &id)? {
            m.slots = slots.iter().filter(|(_, mat)| **mat == id).map(|(slot, _)| slot.clone()).collect();
            m.slot_looks = m.slots.iter().filter_map(|s| Some((s.clone(), looks.get(s)?.clone()))).collect();
            asset.materials.push(m);
        }
    }
    Ok(())
}

/// [`detect_pack`] as a step of ingesting or re-tagging: a pack whose materials can't be worked out is still a
/// good pack, so a failure is only logged.
pub(crate) fn detect_logged(state: &AppState, rt: &Handle, conn: &mut Connection, pack_id: &str) {
    match detect_pack(state, rt, conn, pack_id) {
        Ok(0) => {}
        Ok(n) => tracing::info!(pack = pack_id, materials = n, "materials found"),
        Err(e) => {
            tracing::warn!(pack = pack_id, error = %format!("{e:#}"), "could not look for materials");
            crate::issues::note(conn, crate::issues::MATERIALS, crate::issues::At::pack(pack_id), &format!("{e:#}"));
        }
    }
}

/// Run detection over one pack, as the `materials` job does.
pub(crate) fn run_job(state: &AppState, rt: &Handle, pack_id: &str) -> Result<()> {
    let mut conn = state.pool.get()?;
    crate::extract::read_unreal_settings(state, rt, &conn, pack_id)?;
    let n = detect_pack(state, rt, &mut conn, pack_id)?;
    tracing::info!(pack = pack_id, materials = n, "materials found");
    Ok(())
}

/// A material's sphere turning once, as a WebP sheet (see [`hoard_render::sphere::render_sphere_turntable`]), from
/// its maps, as its own thumbnail is drawn (see [`reads_whole`]). `maps` are each map's role, image and whether its
/// engine reads it as sRGB, largest first. None when there's nothing to shade it with.
pub(crate) fn turntable_sheet(
    maps: &[(String, Vec<u8>, Option<bool>)],
    look: Option<&MaterialLook>,
    cell: u32,
) -> Result<Option<Vec<u8>>> {
    let mut by_role: HashMap<Role, image::RgbaImage> = HashMap::new();
    for (role, bytes, srgb) in maps {
        let Some(role) = Role::parse(role) else { continue };
        if by_role.contains_key(&role) {
            continue;
        }
        if let Ok(img) = image::load_from_memory(bytes) {
            by_role.insert(role, as_read(img.to_rgba8(), role, *srgb, by_alpha(look)));
        }
    }
    let Some(maps) = sphere_maps(by_role, look) else { return Ok(None) };
    let sheet = hoard_render::sphere::render_sphere_turntable(&maps, cell);
    // Lossy, like the sphere's thumbnail: a surface's grain doesn't keep exactly and would weigh a lot.
    Ok(Some(crate::analyze::thumb_bytes(&sheet, false)?))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_a_color_map_is_shrunk_by_its_alpha() {
        // The Underwater canes' opacity map: the mask in red, alpha 0 all over.
        let mask = image::RgbaImage::from_pixel(8, 8, image::Rgba([200, 200, 200, 0]));
        assert_eq!(as_read_at(mask.clone(), Role::Opacity, None, 4, true).get_pixel(0, 0).0[0], 200, "its mask kept");
        assert_eq!(
            as_read_at(mask, Role::BaseColor, None, 4, true).get_pixel(0, 0).0[3],
            0,
            "a color map still see-through"
        );
    }

    #[test]
    fn detail_comes_from_the_maps_that_have_it() {
        assert!(reads_whole(Role::BaseColor, "png", Some(2048)) && reads_whole(Role::NormalDx, "JPG", Some(4096)));
        assert!(!reads_whole(Role::Roughness, "png", Some(2048)), "its thumbnail will do");
        assert!(!reads_whole(Role::Normal, "png", Some(8192)), "slow to read");
        assert!(!reads_whole(Role::Normal, "exr", Some(2048)) && !reads_whole(Role::Normal, "png", None));
        let wide = as_read(image::RgbaImage::new(2048, 1024), Role::Normal, None, false);
        assert_eq!(wide.dimensions(), (DETAIL_PX, DETAIL_PX / 2));
    }

    #[test]
    fn what_a_maps_alpha_holds_is_kept_where_it_is_clear() {
        // A metal map with its smoothness in its alpha: all metal, the left half smooth, the right half rough (alpha 0).
        let metal = image::RgbaImage::from_fn(64, 64, |x, _| image::Rgba([0, 0, 255, if x < 32 { 255 } else { 0 }]));
        for cut in [false, true] {
            let small = as_read(metal.clone(), Role::Metalness, Some(false), cut);
            let small = as_read_at(small, Role::Metalness, Some(false), 8, cut);
            assert_eq!(small.get_pixel(7, 4).0, [0, 0, 255, 0], "still metal where it's rough (cut: {cut})");
        }
        // A color map with its smoothness in its alpha, in a solid material: the color, not black.
        let color = image::RgbaImage::from_fn(64, 64, |x, _| image::Rgba([200, 100, 50, if x < 32 { 255 } else { 0 }]));
        let small = as_read_at(color.clone(), Role::BaseColor, None, 8, false);
        assert_eq!(small.get_pixel(7, 4).0, [200, 100, 50, 0]);
        // Cut out, it's weighted by its alpha, and where wholly clear still keeps its color rather than black.
        let small = as_read_at(color, Role::BaseColor, None, 8, true);
        assert_eq!(small.get_pixel(7, 4).0, [200, 100, 50, 0]);
        assert_eq!(small.get_pixel(0, 4).0, [200, 100, 50, 255]);
    }

    #[test]
    fn maps_are_read_as_their_engine_reads_them() {
        let read = |role, srgb| {
            as_read(image::RgbaImage::from_pixel(1, 1, image::Rgba([188, 188, 188, 255])), role, srgb, false)
                .get_pixel(0, 0)[0]
        };
        assert_eq!(read(Role::Roughness, Some(true)), 128, "roughness saved as sRGB is darker");
        assert_eq!(read(Role::BaseColor, Some(false)), 223, "a color used as it is looks brighter");
        for (role, srgb) in [
            (Role::Roughness, Some(false)),
            (Role::Roughness, None),
            (Role::BaseColor, Some(true)),
            (Role::BaseColor, None),
            (Role::NormalDx, Some(true)),
        ] {
            assert_eq!(read(role, srgb), 188, "{role:?} {srgb:?}");
        }
    }

    #[test]
    fn titles_from_json_beside_the_maps() {
        let file = |path: &str, json: &str| crate::sidecar::read(path, json).unwrap();
        let sidecars = [
            file(
                "Plate/tkxmfcwa.json",
                r#"{"id": "tkxmfcwa", "semanticTags": {"name_formats": {"title": "Metal  Plate"}}}"#,
            ),
            file("Iron/Rusty.json", r#"{"semanticTags": {"name": "Rusty Iron"}}"#),
        ];
        let mut found: Vec<Found> = ["Plate/Plate.material", "Iron/Rusty.material", "Other/Thing.material"]
            .into_iter()
            .map(|p| Found {
                path: p.to_owned(),
                name: "x".to_owned(),
                key: String::new(),
                maps: Vec::new(),
                look: None,
                coat: None,
                sources: Vec::new(),
            })
            .collect();
        name_from_sidecars(&sidecars, &mut found);
        assert_eq!(found.iter().map(|f| f.name.as_str()).collect::<Vec<_>>(), ["Metal Plate", "Rusty Iron", "x"]);
        assert!(crate::sidecar::read("a.json", r#"{"name": "  ", "id": "a", "meta": []}"#).is_none());
    }
}
