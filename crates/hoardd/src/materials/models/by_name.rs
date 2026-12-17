//! What goes in a model's slots when its file says nothing of them but their names: the pack's texture set, or texture,
//! named after the material in the slot. The Furry Girl's FBX files have a `Hair` with no texture, beside a `Hair.png`.

use std::cmp::Reverse;
use std::collections::{BTreeMap, HashMap, HashSet};

use anyhow::Result;
use rusqlite::{Connection, params};
use tokio::runtime::Handle;

use super::linking::{Namesake, slot_reach, within};
use crate::AppState;
use crate::materials::Texture;
use crate::materials::names::{
    Found, Role, dir_key, dir_of, map_stems, material_name, parse_map, resolution_label, stem_of, words,
};

/// By model (its id), the material in each of the slots that take one by name: its path, or its id once it has one.
#[derive(Debug, Default, PartialEq)]
pub(in crate::materials) struct Named(pub(super) BTreeMap<String, BTreeMap<String, String>>);

impl Named {
    pub(super) fn wears(&self, model: &str) -> bool {
        self.0.contains_key(model)
    }

    /// With each material's id (`ids` has them by path) for its path.
    pub(in crate::materials) fn with_ids(self, ids: &HashMap<&str, String>) -> Self {
        let known = |slots: BTreeMap<String, String>| -> BTreeMap<String, String> {
            slots.into_iter().filter_map(|(slot, path)| Some((slot, ids.get(path.as_str())?.clone()))).collect()
        };
        let models = self.0.into_iter().map(|(model, slots)| (model, known(slots)));
        Self(models.filter(|(_, slots)| !slots.is_empty()).collect())
    }
}

/// Read which materials the pack's models leave bare (see [`crate::meshes::bare_materials`]) into `bare_slots` in their
/// meta, for the ones not read yet. A model that can't be read has none. Those converted from Unreal packages have their
/// materials from there.
pub(in crate::materials) fn read_bare_slots(
    state: &AppState,
    rt: &Handle,
    conn: &Connection,
    pack_id: &str,
    textures: &[Texture],
) -> Result<()> {
    if textures.is_empty() {
        return Ok(());
    }
    let todo: Vec<(String, String, String)> = conn
        .prepare(
            "SELECT a.id, a.ext, a.blob_hash FROM assets a WHERE a.pack_id = ?1 AND a.kind = 'model'
                AND a.ext IN ('fbx', 'obj', '3ds', 'glb') AND json_type(a.meta, '$.bare_slots') IS NULL
                AND NOT EXISTS (SELECT 1 FROM asset_origin o WHERE o.asset_id = a.id AND o.ext = 'uasset')",
        )?
        .query_map([pack_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
        .collect::<rusqlite::Result<_>>()?;
    if todo.is_empty() {
        return Ok(());
    }
    let stems: HashSet<String> = textures.iter().map(|t| stem_of(&t.path).to_lowercase()).collect();
    let has = |name: &str| name.rsplit_once('.').is_some_and(|(stem, _)| stems.contains(&stem.to_lowercase()));
    let mut mtls = conn.prepare_cached(
        "SELECT m.path, m.blob_hash FROM asset_links l JOIN assets m ON m.id = l.to_id AND m.ext = 'mtl'
          WHERE l.from_id = ?1",
    )?;
    std::fs::create_dir_all(state.cfg.tmp_dir())?;
    let work = tempfile::Builder::new().prefix("bare-").tempdir_in(state.cfg.tmp_dir())?;
    let mut read = Vec::new();
    for (id, ext, hash) in todo {
        let dir = work.path().join(&id);
        let names = (|| -> Result<Vec<String>> {
            std::fs::create_dir_all(&dir)?;
            let file = dir.join(format!("model.{ext}"));
            rt.block_on(state.blobs.download_to(&hash, &file))?;
            let beside: Vec<(String, String)> =
                mtls.query_map([&id], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
            for (path, hash) in beside {
                let name = path.rsplit(['/', '\\']).next().unwrap_or(&path);
                rt.block_on(state.blobs.download_to(&hash, &dir.join(name)))?;
            }
            crate::meshes::bare_materials(&file, &ext, &has)
        })();
        std::fs::remove_dir_all(&dir).ok();
        let names = names.unwrap_or_else(|e| {
            tracing::debug!(asset = %id, error = %format!("{e:#}"), "bare materials not read");
            Vec::new()
        });
        read.push((id, serde_json::to_string(&names)?));
    }
    let mut slices = crate::db::Slices::new(conn, "materials::models::read_bare_slots");
    for (id, names) in read {
        slices
            .tx()?
            .prepare_cached("UPDATE assets SET meta = json_set(meta, '$.bare_slots', json(?2)) WHERE id = ?1")?
            .execute(params![id, names])?;
    }
    slices.commit()
}

/// A set or a lone texture a slot may be named after.
#[derive(Debug)]
struct Look {
    /// Its name's words, less what only says what it is (see [`plain`]).
    key: Vec<String>,
    /// Whether its name had such words.
    prefixed: bool,
    dir: String,
    of: Of,
}

#[derive(Debug)]
enum Of {
    /// A set, by its place among the found ones.
    Set(usize),
    /// A color map on its own (by its place among the textures), then the other maps of its name beside it.
    Lone(Vec<(usize, Role)>),
}

/// The words of a name that say whose it is: without `T_`, `M_` and the like at its start, and `_Mat` at its end.
fn plain(words: &[String]) -> &[String] {
    let mut words = words;
    if words.len() > 1 && matches!(words[0].as_str(), "t" | "tx" | "tex" | "m" | "mi" | "mat" | "mtl") {
        words = &words[1..];
    }
    if words.len() > 1 && matches!(words[words.len() - 1].as_str(), "mat" | "mtl" | "material") {
        words = &words[..words.len() - 1];
    }
    words
}

/// The words of a material's name, without the number Blender gives a copy (`hair.006`) or Maya's namespace
/// (`girl:hair`). `None` when they don't say what it's of (`Material`, `lambert1`, `N`).
fn slot_words(name: &str) -> Option<Vec<String>> {
    const SAY_NOTHING: [&str; 14] = [
        "material",
        "materials",
        "mat",
        "mtl",
        "default",
        "lambert",
        "phong",
        "blinn",
        "standard",
        "surface",
        "shader",
        "texture",
        "color",
        "map",
    ];
    let name = name.trim().rsplit(':').next()?;
    let name = match name.rsplit_once('.') {
        Some((base, n)) if n.len() == 3 && n.bytes().all(|b| b.is_ascii_digit()) => base,
        _ => name,
    };
    let words = words(name);
    let says = |w: &&String| !SAY_NOTHING.contains(&w.as_str()) && !w.bytes().all(|b| b.is_ascii_digit());
    let letters: usize = words.iter().filter(says).map(|w| w.chars().count()).sum();
    (letters >= 3 && !hoard_render::stand_in_name(name)).then_some(words)
}

/// Where a model is in the pack: for a piece of a file (`Set.fbx/table.glb`), the file's path.
pub(super) fn whole(path: &str) -> &str {
    let mut end = 0;
    for part in path.split_inclusive('/') {
        end += part.len();
        let ext = part.strip_suffix('/').and_then(|p| p.rsplit_once('.')).map(|(_, e)| e.to_lowercase());
        if ext.is_some_and(|e| crate::meshes::reads(&e)) {
            return &path[..end - 1];
        }
    }
    path
}

/// Whether the file is one Fab converted from another of a listing's. Their texture coordinates can be upside down to
/// the originals', so neither's textures go on the other.
fn converted(path: &str) -> bool {
    path.split('/').next().is_some_and(|top| top.eq_ignore_ascii_case("converted-files"))
}

/// What each bare slot of the pack's models takes (see [`read_bare_slots`]), by path: the set among `found` with the
/// material's name (or the model's and the material's, `Tea_Table` in `Tea.fbx`), or a texture with it, within the model's
/// reach (see [`slot_reach`]) and nearest to it. Textures taken that are in no set become one, added to `found`. A slot
/// that two different ones would fit as well takes neither. A model that wears a texture or material named after itself
/// only changes when all its slots find their own.
pub(in crate::materials) fn named_slots(
    conn: &Connection,
    pack_id: &str,
    textures: &[Texture],
    found: &mut Vec<Found>,
) -> Result<Named> {
    let models: Vec<(String, String, String, bool)> = conn
        .prepare(
            "SELECT a.id, a.path, json_extract(a.meta, '$.bare_slots'),
                    EXISTS (SELECT 1 FROM asset_links l WHERE l.from_id = a.id AND l.rel = 'guess')
               FROM assets a
              WHERE a.pack_id = ?1 AND a.kind = 'model' AND json_array_length(a.meta, '$.bare_slots') > 0
              ORDER BY a.path",
        )?
        .query_map([pack_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let mut out = Named::default();
    if models.is_empty() {
        return Ok(out);
    }
    let looks = looks(textures, found);
    let mut by_key: HashMap<String, Vec<usize>> = HashMap::new();
    for (i, l) in looks.iter().enumerate() {
        by_key.entry(l.key.join(" ")).or_default().push(i);
    }
    let sets: Vec<(Vec<String>, String)> = found
        .iter()
        .filter(|f| color_of(f).is_some())
        .map(|f| (words(stem_of(&f.path)), dir_key(dir_of(&f.path))))
        .collect();
    let colors: Vec<&str> = looks
        .iter()
        .map(|l| {
            let color = match &l.of {
                Of::Set(f) => color_of(&found[*f]),
                Of::Lone(maps) => maps.first().map(|(t, _)| *t),
            };
            color.map_or("", |t| textures[t].hash.as_str())
        })
        .collect();
    // The set made of each lone texture taken.
    let mut made: HashMap<usize, Option<String>> = HashMap::new();
    let mut paths: HashSet<String> =
        found.iter().map(|f| f.path.to_lowercase()).chain(textures.iter().map(|t| t.path.to_lowercase())).collect();
    for (id, path, bare, guessed) in models {
        if stem_of(&path).contains('@') {
            continue;
        }
        let bare: Vec<String> = serde_json::from_str(&bare)?;
        let home = whole(&path);
        let dir: Vec<&str> = dir_of(home).split('/').filter(|s| !s.is_empty()).collect();
        let reach = slot_reach(&dir);
        let model = words(stem_of(home));
        let fit = |slot: &str| -> Option<usize> {
            let full = slot_words(slot)?;
            let key = plain(&full);
            let both: Vec<String> = model.iter().chain(key).cloned().collect();
            // How well one fits: nearest first, then by its whole name, then a set before a lone texture.
            let rank = |i: usize| {
                let l = &looks[i];
                let shared = l.dir.split('/').filter(|s| !s.is_empty()).zip(&dir);
                let shared = shared.take_while(|(a, b)| a.eq_ignore_ascii_case(b)).count();
                let same = l.key == key && l.prefixed == (key.len() != full.len());
                (shared, same, matches!(l.of, Of::Set(_)))
            };
            let fits: Vec<usize> = [key, &both[..]]
                .iter()
                .filter_map(|k| by_key.get(&k.join(" ")))
                .flatten()
                .copied()
                .filter(|&i| reach.is_empty() || within(&looks[i].dir, &reach))
                .filter(|&i| converted(&looks[i].dir) == converted(home))
                .collect();
            let best = *fits.iter().max_by_key(|&&i| (rank(i), Reverse(i)))?;
            fits.iter().all(|&i| rank(i) < rank(best) || colors[i] == colors[best]).then_some(best)
        };
        let fits: Vec<(&String, usize)> = bare.iter().filter_map(|slot| Some((slot, fit(slot)?))).collect();
        let itself = || {
            let model = Namesake::new(&path);
            guessed || sets.iter().any(|(key, dir)| model.is_of(key, dir))
        };
        if fits.is_empty() || fits.len() < bare.len() && itself() {
            continue;
        }
        let mut slots = BTreeMap::new();
        for (slot, i) in fits {
            let set = match &looks[i].of {
                Of::Set(f) => Some(found[*f].path.clone()),
                Of::Lone(maps) => made
                    .entry(i)
                    .or_insert_with(|| {
                        let set = lone_set(maps, textures);
                        let path = paths.insert(set.path.to_lowercase()).then(|| set.path.clone())?;
                        found.push(set);
                        Some(path)
                    })
                    .clone(),
            };
            if let Some(set) = set {
                slots.insert(slot.clone(), set);
            }
        }
        if !slots.is_empty() {
            out.0.insert(id, slots);
        }
    }
    Ok(out)
}

/// A set's color map.
fn color_of(f: &Found) -> Option<usize> {
    f.maps.iter().find(|(_, role, _)| *role == Role::BaseColor).map(|(i, ..)| *i)
}

/// The textures of one name in a folder: the ones just of that name or named as its color map, and its other maps.
type Group = (Vec<usize>, Vec<(usize, Role)>);

/// What slots may be named after: the sets with a color map, and the textures in no set that may be one.
fn looks(textures: &[Texture], found: &[Found]) -> Vec<Look> {
    let look = |name: &[String], dir: &str, of| {
        let key = plain(name).to_vec();
        Look { prefixed: key.len() != name.len(), key, dir: dir.to_owned(), of }
    };
    let mut out: Vec<Look> = found
        .iter()
        .enumerate()
        .filter(|(_, f)| color_of(f).is_some())
        .map(|(i, f)| look(&words(stem_of(&f.path)), dir_of(&f.path), Of::Set(i)))
        .collect();
    let taken: HashSet<usize> = found.iter().flat_map(|f| f.maps.iter().map(|(i, ..)| *i)).collect();
    let stems = map_stems(&textures.iter().map(|t| t.path.as_str()).collect::<Vec<_>>());
    // By folder and name.
    let mut groups: BTreeMap<(&str, Vec<String>), Group> = BTreeMap::new();
    for (i, (t, stem)) in textures.iter().zip(stems).enumerate() {
        if taken.contains(&i) || !crate::tagger::could_be_map(&t.path) {
            continue;
        }
        let dir = dir_of(&t.path);
        match parse_map(stem).filter(|m| !m.weak) {
            Some(m) if m.role == Role::BaseColor => groups.entry((dir, words(&m.base))).or_default().0.push(i),
            Some(m) => groups.entry((dir, words(&m.base))).or_default().1.push((i, m.role)),
            None => groups.entry((dir, words(stem))).or_default().0.push(i),
        }
    }
    for ((dir, name), (colors, others)) in groups {
        // Of several sizes or formats of it, the largest.
        let Some(&color) = colors.iter().max_by_key(|&&i| (textures[i].size_px, Reverse(i))) else { continue };
        if !name.is_empty() {
            let maps = std::iter::once((color, Role::BaseColor)).chain(others).collect();
            out.push(look(&name, dir, Of::Lone(maps)));
        }
    }
    out
}

/// The set a lone color map makes with the other maps of its name.
fn lone_set(maps: &[(usize, Role)], textures: &[Texture]) -> Found {
    let path = textures[maps[0].0].path.as_str();
    let (dir, stem) = (dir_of(path), map_stems(&[path])[0]);
    let mut maps: Vec<(usize, Role, Option<String>)> =
        maps.iter().map(|(i, role)| (*i, *role, textures[*i].size_px.map(resolution_label))).collect();
    maps.sort_by_key(|(_, role, _)| *role);
    Found {
        path: if dir.is_empty() { format!("{stem}.material") } else { format!("{dir}/{stem}.material") },
        name: material_name(stem, dir),
        key: words(stem).join("_"),
        maps,
        look: None,
        coat: None,
        sources: Vec::new(),
    }
}
