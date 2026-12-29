//! Which models wear which materials: by what their files name, the slots Unity's .meta files give them, and a material only one object wears made part of it.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use anyhow::Result;
use hoard_core::MaterialLook;
use rusqlite::{Connection, params};

use super::by_name::{Named, whole};
use crate::db;
use crate::materials::IS_MATERIAL;
use crate::materials::names::{dir_key, dir_of, stem_of, words};
use crate::materials::prefabs::PrefabWear;
use crate::materials::unreal::Wear;

/// Link the pack's models to the materials made for them: an OBJ to the swatches its `.mtl` defines, and by name,
/// `Barrel.fbx` or `vlkhcbxia_LOD0.fbx` in the material's folder (or above it) to the `Barrel` or `vlkhcbxia`
/// material. A model that links to a material's maps shows the material already; naming is for the models that name
/// no textures, and whose slots neither `unreal` nor `by_name` has anything for.
pub(in crate::materials) fn link_models(
    tx: &Connection,
    pack_id: &str,
    unreal: &Slotted,
    prefabs: &PrefabWear,
    by_name: &Named,
) -> Result<()> {
    tx.execute(
        &format!(
            "DELETE FROM asset_links WHERE rel = 'material'
               AND to_id IN (SELECT a.id FROM assets a WHERE a.pack_id = ?1 AND {IS_MATERIAL})"
        ),
        [pack_id],
    )?;
    tx.execute(
        &format!(
            "INSERT INTO asset_links (from_id, to_id, rel)
             SELECT o.from_id, a.id, 'material' FROM assets a
               JOIN asset_links s ON s.from_id = a.id AND s.rel = 'sidecar'
               JOIN assets f ON f.id = s.to_id AND f.ext = 'mtl'
               JOIN asset_links o ON o.to_id = f.id AND o.rel = 'material'
              WHERE a.pack_id = ?1 AND {IS_MATERIAL}
             ON CONFLICT DO NOTHING"
        ),
        [pack_id],
    )?;
    let slotted = link_unity_slots(tx, pack_id, prefabs, by_name)?;
    // Swatches go only where a `.mtl` puts them: a color has no name to match by.
    let materials: Vec<(String, String, String, bool)> = {
        let mut stmt = tx.prepare(&format!(
            "SELECT a.id, a.path, (SELECT group_concat(m.texture_id) FROM material_maps m WHERE m.material_id = a.id),
                    EXISTS (SELECT 1 FROM asset_links s JOIN assets f ON f.id = s.to_id AND f.ext = 'mat'
                             WHERE s.from_id = a.id AND s.rel = 'sidecar')
             FROM assets a WHERE a.pack_id = ?1 AND {IS_MATERIAL}
               AND NOT EXISTS (SELECT 1 FROM asset_links s JOIN assets f ON f.id = s.to_id AND f.ext = 'mtl'
                                WHERE s.from_id = a.id AND s.rel = 'sidecar')"
        ))?;
        stmt.query_map([pack_id], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get::<_, Option<String>>(2)?.unwrap_or_default(), r.get(3)?))
        })?
        .collect::<rusqlite::Result<_>>()?
    };
    if materials.is_empty() {
        return Ok(());
    }
    let models: Vec<(String, String)> = {
        let mut stmt = tx.prepare("SELECT id, path FROM assets WHERE pack_id = ?1 AND kind = 'model'")?;
        stmt.query_map([pack_id], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?
    };
    let mut links_to = tx.prepare_cached("SELECT 1 FROM asset_links WHERE from_id = ?1 AND to_id = ?2")?;
    let mut insert = tx.prepare_cached(
        "INSERT INTO asset_links (from_id, to_id, rel) VALUES (?1, ?2, 'material') ON CONFLICT DO NOTHING",
    )?;
    // Each material's name and folder, worked out once rather than once per model: a big pack has thousands of each.
    let keyed: Vec<(Vec<String>, String)> =
        materials.iter().map(|(_, path, ..)| (words(stem_of(path)), dir_key(dir_of(path)))).collect();
    for (model_id, model_path) in &models {
        if stem_of(model_path).contains('@') || unreal.contains_key(model_id) || by_name.wears(model_id) {
            continue;
        }
        // A piece of a GLB has the textures it wore in there: one with none (a soap dispenser) is a plain color, not
        // the pack's `soap`.
        let file = whole(model_path);
        if file.len() < model_path.len() && file.to_lowercase().ends_with(".glb") {
            continue;
        }
        let model = Namesake::new(model_path);
        for ((mat_id, _, maps, unity), (key, mat_dir)) in materials.iter().zip(&keyed) {
            // A model whose slots wear Unity's materials wears no others of Unity's by its file name.
            if *unity && slotted.contains(model_id) {
                continue;
            }
            if !model.is_of(key, mat_dir) {
                continue;
            }
            let uses_maps = maps.split(',').any(|t| links_to.exists(params![model_id, t]).unwrap_or(false));
            if !uses_maps {
                insert.execute(params![model_id, mat_id])?;
            }
        }
    }
    Ok(())
}

/// A model, for seeing whether it's named after a material, as [`link_models`] matches them.
pub(super) struct Namesake {
    words: Vec<String>,
    dir: String,
    below: String,
}

impl Namesake {
    pub(super) fn new(path: &str) -> Self {
        let dir = dir_key(dir_of(path));
        Self { words: words(stem_of(path)), below: format!("{dir}/"), dir }
    }

    /// Whether the material in the folder `dir` (see [`dir_key`]) whose name is these words is the model's.
    pub(super) fn is_of(&self, key: &[String], dir: &str) -> bool {
        (self.dir == dir || dir.starts_with(&self.below) || self.dir.is_empty())
            && !key.is_empty()
            && self.words.len() >= key.len()
            && self.words[..key.len()] == *key
    }
}

/// For each model (by id) exported from Unreal, the set (by path) each of its slots wears, and how it's drawn.
pub(in crate::materials) type Slotted = BTreeMap<String, BTreeMap<String, (String, MaterialLook)>>;

/// What [`unreal_slots`] found: the slots it could put a material in, and by model the ones it couldn't (a material
/// it didn't work out, or one the pack doesn't have, such as Unreal's own `WorldGridMaterial`), which are drawn in a
/// checker as Unreal draws a slot with no material, rather than in whatever color the export left them.
#[derive(Debug, Default)]
pub(in crate::materials) struct UnrealSlots {
    pub(in crate::materials) worn: Slotted,
    pub(in crate::materials) unknown: BTreeMap<String, Vec<String>>,
}

/// What the slots of the pack's models wear, by the converted Unreal materials in them. Unreal names an FBX's materials
/// after its own (`MI_Rock`) and their textures after the files they were once imported from, which the pack doesn't
/// have. So each slot is matched to the material of that name among the ones the model's package uses, which it's
/// linked to, and takes the set that material draws with.
pub(in crate::materials) fn unreal_slots(conn: &Connection, pack_id: &str, wears: &[Wear]) -> Result<UnrealSlots> {
    let mut out = UnrealSlots::default();
    let by_material: HashMap<&str, &Wear> = wears.iter().map(|w| (w.material.as_str(), w)).collect();
    // A model linked to any converted Unreal material is one Unreal exported, whether or not any is worked out.
    let mut models: BTreeMap<String, (String, HashMap<String, &Wear>)> = BTreeMap::new();
    let mut stmt = conn.prepare(
        "SELECT a.id, json_extract(a.meta, '$.material_names'), l.to_id, o.path FROM assets a
           JOIN asset_links l ON l.from_id = a.id AND l.rel = 'material'
           JOIN asset_origin o ON o.asset_id = l.to_id
          WHERE a.pack_id = ?1 AND a.kind = 'model' AND json_array_length(a.meta, '$.material_names') > 0
          ORDER BY o.path",
    )?;
    let mut rows = stmt.query([pack_id])?;
    while let Some(r) = rows.next()? {
        let (_, has) = models.entry(r.get(0)?).or_insert((r.get(1)?, HashMap::new()));
        let Some(wear) = by_material.get(r.get::<_, String>(2)?.as_str()) else { continue };
        has.entry(stem_of(&r.get::<_, String>(3)?).to_lowercase()).or_insert(wear);
    }
    for (model, (names, has)) in models {
        let names: Vec<String> = serde_json::from_str(&names).unwrap_or_default();
        let mut unknown = Vec::new();
        let slots: BTreeMap<String, (String, MaterialLook)> = names
            .into_iter()
            .filter_map(|name| {
                let key = name.to_lowercase();
                // A material in several slots is numbered from the second on: `MI_Leaves`, `MI_Leaves_2`.
                let numbered = || {
                    let (base, n) = key.rsplit_once('_')?;
                    has.get(base).filter(|_| !n.is_empty() && n.bytes().all(|b| b.is_ascii_digit()))
                };
                let Some(wear) = has.get(&key).or_else(numbered) else {
                    unknown.push(name);
                    return None;
                };
                Some((name, (wear.set.clone(), wear.look.clone())))
            })
            .collect();
        if !unknown.is_empty() {
            out.unknown.insert(model.clone(), unknown);
        }
        if !slots.is_empty() {
            out.worn.insert(model, slots);
        }
    }
    Ok(out)
}

/// Put what [`unreal_slots`] found on the models: each is linked to the materials it wears, `material_slots` in its meta
/// says which slot wears which (`ids` has each material's, by path), as for Unity's, and `slot_looks` how. A model
/// whose slots changed, or wear a material in `repainted`, is drawn again, whoever drew it last: a browser drew it without them too.
pub(in crate::materials) fn link_unreal_slots(
    slices: &mut db::Slices<'_>,
    pack_id: &str,
    slots: &UnrealSlots,
    ids: &HashMap<&str, String>,
    repainted: &HashSet<String>,
) -> Result<()> {
    type Value = serde_json::Value;
    let worn: HashMap<String, (Value, Value, Value)> = slices
        .tx()?
        .prepare(
            "SELECT id, json_extract(meta, '$.material_slots'), json_extract(meta, '$.slot_looks'),
                    json_extract(meta, '$.unknown_slots') FROM assets
              WHERE pack_id = ?1 AND kind = 'model'
                AND (json_type(meta, '$.slot_looks') IS NOT NULL OR json_type(meta, '$.unknown_slots') IS NOT NULL)",
        )?
        .query_map([pack_id], |r| {
            let json = |s: Option<String>| s.and_then(|s| serde_json::from_str(&s).ok()).unwrap_or_default();
            Ok((r.get(0)?, (json(r.get(1)?), json(r.get(2)?), json(r.get(3)?))))
        })?
        .collect::<rusqlite::Result<_>>()?;
    let redraw = |tx: &Connection, model: &str| -> Result<()> {
        // Dressed ones are undressed first, in case it wears nothing now (see `dress_models`).
        tx.prepare_cached(
            "UPDATE assets SET meta = json_set(json_remove(meta, '$.thumb_dressed'), '$.redress', 1)
              WHERE id = ?1 AND json_type(meta, '$.thumb_dressed') IS NOT NULL",
        )?
        .execute([model])?;
        tx.prepare_cached(
            "UPDATE assets SET thumb_source = NULL WHERE id = ?1 AND thumb_source IN ('browser', 'browser-partial')",
        )?
        .execute([model])?;
        // Its turntable, front view and measured strip are drawn when next asked for.
        tx.prepare_cached(
            "DELETE FROM derivatives WHERE asset_id = ?1
               AND (kind LIKE 'as:turntable.%' OR kind LIKE 'as:front.%' OR kind LIKE 'as:measured.%')",
        )?
        .execute([model])?;
        Ok(())
    };
    let mut dressed = HashSet::new();
    let models: BTreeSet<&String> = slots.worn.keys().chain(slots.unknown.keys()).collect();
    for model in models {
        let mut wears = serde_json::Map::new();
        let mut looks = serde_json::Map::new();
        for (slot, (set, look)) in slots.worn.get(model).into_iter().flatten() {
            let Some(id) = ids.get(set.as_str()) else { continue };
            wears.insert(slot.clone(), id.as_str().into());
            looks.insert(slot.clone(), serde_json::to_value(look)?);
        }
        let unknown = slots.unknown.get(model).map_or(Value::Null, |u| u.iter().map(String::as_str).collect());
        if wears.is_empty() && unknown.is_null() {
            continue;
        }
        dressed.insert(model);
        let tx = slices.tx()?;
        for id in wears.values().filter_map(serde_json::Value::as_str) {
            tx.prepare_cached(
                "INSERT INTO asset_links (from_id, to_id, rel) VALUES (?1, ?2, 'material') ON CONFLICT DO NOTHING",
            )?
            .execute(params![model, id])?;
        }
        let fresh = wears.values().filter_map(serde_json::Value::as_str).any(|id| repainted.contains(id));
        // None stored reads as null.
        let or_null = |m: serde_json::Map<String, Value>| if m.is_empty() { Value::Null } else { Value::Object(m) };
        let now = (or_null(wears), or_null(looks), unknown);
        if worn.get(model.as_str()) == Some(&now) && !fresh {
            continue;
        }
        redraw(tx, model)?;
        tx.prepare_cached(
            // Each replaced whole (a patch would merge a slot map into the old one), and one that's null left out.
            "UPDATE assets SET meta = json_patch(
                    json_remove(meta, '$.material_slots', '$.slot_looks', '$.unknown_slots'),
                    json_object('material_slots', json(?2), 'slot_looks', json(?3), 'unknown_slots', json(?4)))
              WHERE id = ?1",
        )?
        .execute(params![model, now.0.to_string(), now.1.to_string(), now.2.to_string()])?;
    }
    for model in worn.keys().filter(|m| !dressed.contains(m)) {
        let tx = slices.tx()?;
        redraw(tx, model)?;
        tx.prepare_cached(
            "UPDATE assets SET meta = json_remove(meta, '$.material_slots', '$.slot_looks', '$.unknown_slots')
              WHERE id = ?1",
        )?
        .execute([model])?;
    }
    Ok(())
}

/// Unity puts a `.mat` in each of a model's material slots: the one its importer's `.meta` names for the slot
/// (`unity_remaps`); for a model of one slot, the one the pack's prefabs draw it with (see [`PrefabWear`]); or else
/// one named after the slot (or after the model and the slot, `Crate-Paint`) within the
/// model's reach (see [`slot_reach`]), the nearest to the model where several are. Each model wearing them is linked
/// to them, and `material_slots` in its meta says which slot wears which (by material id), for drawing it. Slots Unity
/// has nothing for wear what's named after them (`named`). Returns the models that wear any. Models exported from Unreal
/// (with `slot_looks`) are left to [`link_unreal_slots`].
pub(super) fn link_unity_slots(
    tx: &Connection,
    pack_id: &str,
    prefabs: &PrefabWear,
    named: &Named,
) -> Result<HashSet<String>> {
    let worn: HashMap<String, serde_json::Value> = tx
        .prepare(
            "SELECT id, json_extract(meta, '$.material_slots') FROM assets
              WHERE pack_id = ?1 AND kind = 'model' AND json_extract(meta, '$.material_slots') IS NOT NULL
                AND json_type(meta, '$.slot_looks') IS NULL",
        )?
        .query_map([pack_id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))?
        .filter_map(|r| r.map(|(id, s)| serde_json::from_str(&s).ok().map(|v| (id, v))).transpose())
        .collect::<rusqlite::Result<_>>()?;
    tx.execute(
        "UPDATE assets SET meta = json_remove(meta, '$.material_slots')
          WHERE pack_id = ?1 AND kind = 'model' AND json_extract(meta, '$.material_slots') IS NOT NULL
            AND json_type(meta, '$.slot_looks') IS NULL",
        [pack_id],
    )?;
    let unity: Vec<(String, String)> = tx
        .prepare(&format!(
            "SELECT a.id, f.path FROM assets a
               JOIN asset_links s ON s.from_id = a.id AND s.rel = 'sidecar'
               JOIN assets f ON f.id = s.to_id AND f.ext = 'mat'
              WHERE a.pack_id = ?1 AND {IS_MATERIAL} ORDER BY f.path"
        ))?
        .query_map([pack_id], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let mut wears = if unity.is_empty() { BTreeMap::new() } else { unity_slots(tx, pack_id, prefabs, &unity)? };
    for (model, slots) in &named.0 {
        let has = wears.entry(model.clone()).or_default();
        for (slot, material) in slots {
            if !has.contains_key(slot) {
                has.insert(slot.clone(), material.as_str().into());
            }
        }
    }
    // A thumbnail dressed in materials a model no longer wears, or in one for all its slots before each had its own, is
    // drawn again (see [`dress_models`]).
    let mut changed = tx.prepare_cached(
        "UPDATE assets SET meta = json_set(json_remove(meta, '$.thumb_dressed'), '$.redress', 1)
          WHERE id = ?1 AND thumb_hash IS json_extract(meta, '$.thumb_dressed')",
    )?;
    let mut insert = tx.prepare_cached(
        "INSERT INTO asset_links (from_id, to_id, rel) VALUES (?1, ?2, 'material') ON CONFLICT DO NOTHING",
    )?;
    let mut save =
        tx.prepare_cached("UPDATE assets SET meta = json_set(meta, '$.material_slots', json(?2)) WHERE id = ?1")?;
    for (model, slots) in &wears {
        for material in slots.values().filter_map(serde_json::Value::as_str) {
            insert.execute(params![model, material])?;
        }
        let slots = serde_json::Value::Object(slots.clone());
        if worn.get(model) != Some(&slots) {
            changed.execute([model])?;
        }
        save.execute(params![model, slots.to_string()])?;
    }
    for model in worn.keys().filter(|m| !wears.contains_key(*m)) {
        changed.execute([model])?;
    }
    Ok(wears.into_keys().collect())
}

/// Which of Unity's materials (`unity`: each one's id, and its `.mat`'s path) go in which slots, by model, for
/// [`link_unity_slots`]. Models that wear none are left out.
fn unity_slots(
    tx: &Connection,
    pack_id: &str,
    prefabs: &PrefabWear,
    unity: &[(String, String)],
) -> Result<BTreeMap<String, serde_json::Map<String, serde_json::Value>>> {
    let mut out = BTreeMap::new();
    let by_file: HashMap<&str, &str> = unity.iter().map(|(id, path)| (path.as_str(), id.as_str())).collect();
    let guids: HashMap<String, String> = tx
        .prepare("SELECT guid, path FROM unity_guids WHERE pack_id = ?1")?
        .query_map([pack_id], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let remaps: HashMap<(String, String), String> = tx
        .prepare("SELECT path, slot, guid FROM unity_remaps WHERE pack_id = ?1")?
        .query_map([pack_id], |r| Ok(((r.get(0)?, r.get(1)?), r.get(2)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let unity_words: Vec<Vec<String>> = unity.iter().map(|(_, path)| words(stem_of(path))).collect();
    let models: Vec<(String, String, String)> = tx
        .prepare(
            "SELECT id, path, json_extract(meta, '$.material_names') FROM assets
              WHERE pack_id = ?1 AND kind = 'model' AND json_array_length(meta, '$.material_names') > 0
                AND json_type(meta, '$.slot_looks') IS NULL",
        )?
        .query_map([pack_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
        .collect::<rusqlite::Result<_>>()?;
    for (model_id, model_path, names) in models {
        let names: Vec<String> = serde_json::from_str(&names).unwrap_or_default();
        let model_words = words(stem_of(&model_path));
        let model_dir: Vec<&str> = dir_of(&model_path).split('/').filter(|s| !s.is_empty()).collect();
        let reach = slot_reach(&model_dir);
        let mut slots = serde_json::Map::new();
        // A file that names one material nobody made (left from the artist's scene) is drawn in what its prefabs give it.
        let from_prefabs = (names.len() == 1)
            .then(|| prefabs.only_material(&model_path))
            .flatten()
            .and_then(|p| by_file.get(p).copied());
        for name in names {
            let remapped = remaps
                .get(&(model_path.clone(), name.clone()))
                .and_then(|g| guids.get(g))
                .and_then(|p| by_file.get(p.as_str()).copied());
            let by_name = || {
                let key = words(&name);
                if key.is_empty() {
                    return None;
                }
                let both: Vec<String> = model_words.iter().chain(&key).cloned().collect();
                (0..unity.len())
                    .filter(|&i| unity_words[i] == key || unity_words[i] == both)
                    .filter(|&i| reach.is_empty() || within(dir_of(&unity[i].1), &reach))
                    // The nearest: the most folders shared with the model, then the first by path.
                    .max_by_key(|&i| {
                        let shared = dir_of(&unity[i].1)
                            .split('/')
                            .filter(|s| !s.is_empty())
                            .zip(&model_dir)
                            .take_while(|(a, b)| a.eq_ignore_ascii_case(b))
                            .count();
                        (shared, std::cmp::Reverse(i))
                    })
                    .map(|i| unity[i].0.as_str())
            };
            if let Some(mat_id) = remapped.or(from_prefabs).or_else(by_name) {
                slots.insert(name, mat_id.into());
            }
        }
        if !slots.is_empty() {
            out.insert(model_id, slots);
        }
    }
    Ok(out)
}

/// Where a material named after a model's slot may come from. In a Unity project, the project (the folder holding
/// its `Assets`), as Unity looks for one no further; elsewhere, the model's own part of the pack, its folder's parent
/// and below. Either way a bundle's other kits are out of reach: "skin" in one character kit isn't another's.
pub(super) fn slot_reach(model_dir: &[&str]) -> String {
    let end = match model_dir.iter().rposition(|s| s.eq_ignore_ascii_case("assets")) {
        Some(i) => i + 1,
        None => model_dir.len().saturating_sub(1),
    };
    model_dir[..end].join("/")
}

/// Whether `dir` is `root` or a folder inside it, ignoring case.
pub(super) fn within(dir: &str, root: &str) -> bool {
    dir.get(..root.len()).is_some_and(|head| head.eq_ignore_ascii_case(root))
        && (dir.len() == root.len() || dir.as_bytes()[root.len()] == b'/')
}

/// The object a model is of: its folder and name without an LOD number, so `Rock_LOD0.fbx` and `Rock_LOD3.fbx` are
/// one rock.
pub(super) fn object_key(path: &str) -> String {
    let mut words = words(stem_of(path));
    if words.len() > 2 && words[words.len() - 2] == "lod" && words[words.len() - 1].bytes().all(|b| b.is_ascii_digit())
    {
        words.truncate(words.len() - 2);
    }
    format!("{}/{}", dir_key(dir_of(path)), words.join(" "))
}

/// A material only one object uses (a model, or that model's LODs) is part of it, as its maps are part of the
/// material: it goes out of the grid ([`db::SUPPORTING`]), and the model shows it. `owned_by` in its meta names the
/// model, its most detailed LOD. A material several objects share, or none, stays in the grid as itself.
pub(in crate::materials) fn mark_owned(tx: &Connection, pack_id: &str) -> Result<()> {
    let users: Vec<(String, String, String)> = {
        // CROSS JOIN keeps the order written: left to itself, SQLite went through every model in the library for each
        // material, 14 seconds for a pack with 181.
        let mut stmt = tx.prepare(&format!(
            "SELECT a.id, o.id, o.path FROM assets a
               CROSS JOIN asset_links l ON l.to_id = a.id AND l.rel = 'material'
               CROSS JOIN assets o ON o.id = l.from_id AND o.kind = 'model'
              WHERE a.pack_id = ?1 AND {IS_MATERIAL}
             UNION
             SELECT a.id, o.id, o.path FROM assets a
               CROSS JOIN material_maps m ON m.material_id = a.id
               CROSS JOIN asset_links l ON l.to_id = m.texture_id
               CROSS JOIN assets o ON o.id = l.from_id AND o.kind = 'model'
              WHERE a.pack_id = ?1 AND {IS_MATERIAL}
             ORDER BY 3"
        ))?;
        stmt.query_map([pack_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.collect::<rusqlite::Result<_>>()?
    };
    // Each material's objects, and the first model of each by path (LOD0 before LOD1).
    let mut objects: HashMap<&str, BTreeMap<String, &str>> = HashMap::new();
    for (material, model, path) in &users {
        objects.entry(material).or_default().entry(object_key(path)).or_insert(model);
    }
    tx.execute(
        &format!(
            "UPDATE assets AS a SET meta = json_remove(a.meta, '$.owned_by')
              WHERE a.pack_id = ?1 AND {IS_MATERIAL} AND json_extract(a.meta, '$.owned_by') IS NOT NULL"
        ),
        [pack_id],
    )?;
    let mut own = tx.prepare_cached("UPDATE assets SET meta = json_set(meta, '$.owned_by', ?2) WHERE id = ?1")?;
    for (material, by) in &objects {
        if let [(_, model)] = by.iter().collect::<Vec<_>>()[..] {
            own.execute(params![material, model])?;
        }
    }
    Ok(())
}
