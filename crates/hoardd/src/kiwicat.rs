//! Kiwicat's import options: the small JSON file `<model>.import` beside each of its models (`crate.glb` and
//! `crate.glb.import`), holding the options its author set, which Kiwicat applies when it loads the model:
//!
//! ```json
//! { "origin": "source", "scale": 1, "doubleSided": "source", "lod0": { "ratio": 1 } }
//! ```
//!
//! Godot names its own sidecar the same way, but Godot's is an INI-style text file (`[remap]` …) that only makes sense
//! inside a Godot project, and is still left out of a pack (see `ingest::unpack::is_sidecar`). Kiwicat's parses as a
//! JSON object, which tells them apart.
//!
//! A Kiwicat sidecar is kept as a file of the pack, read as `import_options` in its meta, and linked from its model
//! (`LinkRel::Options`): hidden from the grid and sent wherever the model's files go, beside it under its own name.
//! The model shows its options, and its listed size is the size it's used at (`scale`), see [`apply`]; what's drawn
//! and worked out to measure it (its measured views, its placement) is scaled so too, see [`scaled`]. What's sent is
//! the file as it is, the options beside it: Kiwicat scales it itself.

use std::cell::Cell;
use std::path::Path;

use anyhow::Result;
use hoard_core::AssetKind;
use rusqlite::{Connection, OptionalExtension};
use serde_json::{Map, Value, json};

/// Larger files aren't import options.
const MAX_BYTES: u64 = 64 << 10;

/// The model a sidecar named `<model>.import` is for (`Props/crate.glb` for `Props/crate.glb.import`), when it's
/// named after a model.
pub(crate) fn model_of(rel: &str) -> Option<&str> {
    let cut = rel.len().checked_sub(".import".len())?;
    if !rel.is_char_boundary(cut) || !rel[cut..].eq_ignore_ascii_case(".import") {
        return None;
    }
    let model = &rel[..cut];
    let file = model.rsplit('/').next().unwrap_or(model);
    let ext = file.rsplit_once('.').map(|(_, e)| e.to_ascii_lowercase())?;
    (AssetKind::from_ext(&ext) == AssetKind::Model).then_some(model)
}

/// Whether `local`, at `rel` in its pack, is a Kiwicat sidecar: named after a model that sits beside it, and a JSON
/// object.
pub(crate) fn is_sidecar(local: &Path, rel: &str) -> bool {
    let Some(model) = model_of(rel) else { return false };
    let model_file = model.rsplit('/').next().unwrap_or(model);
    // Named exactly, case and all, as everything after matches it by its path: on Windows or macOS `Crate.GLTF.import`
    // beside `crate.gltf` would pass a look for the file, then name nothing, and be dropped with the .gltf packed.
    let beside = local.parent().and_then(|dir| std::fs::read_dir(dir).ok()).is_some_and(|entries| {
        entries.flatten().any(|e| e.file_name() == model_file && e.file_type().is_ok_and(|t| t.is_file()))
    });
    beside && read(local).is_some()
}

/// The options a sidecar holds, if it's a JSON object.
pub(crate) fn read(local: &Path) -> Option<Map<String, Value>> {
    if std::fs::metadata(local).ok()?.len() > MAX_BYTES {
        return None;
    }
    parse(&std::fs::read(local).ok()?)
}

/// The options in a sidecar's bytes, if they're a JSON object (a byte-order mark allowed).
pub(crate) fn parse(bytes: &[u8]) -> Option<Map<String, Value>> {
    let bytes = bytes.strip_prefix(b"\xEF\xBB\xBF").unwrap_or(bytes);
    match serde_json::from_slice(bytes).ok()? {
        Value::Object(map) => Some(map),
        _ => None,
    }
}

/// How much bigger the model is used than its file has it, along X, Y and Z: `scale` as one number, or as three.
/// `None` for no scale, or one that isn't positive.
pub(crate) fn scale(options: &Map<String, Value>) -> Option<[f64; 3]> {
    let ok = |v: &Value| v.as_f64().filter(|n| n.is_finite() && *n > 0.0);
    match options.get("scale")? {
        Value::Array(xyz) if xyz.len() == 3 => Some([ok(&xyz[0])?, ok(&xyz[1])?, ok(&xyz[2])?]),
        v => ok(v).map(|n| [n; 3]),
    }
}

/// [`scale`], where it changes the model's size.
fn resized(options: &Map<String, Value>) -> Option<[f64; 3]> {
    scale(options).filter(|s| s.iter().any(|n| (n - 1.0).abs() > 1e-9))
}

/// Model `id`'s scale as it's used, from its sidecar's options: `None` when it has none, or they don't resize it. A
/// piece cut from a model (`piece_of`) is used at its model's scale, unless options of its own say otherwise.
pub(crate) fn scale_of(conn: &Connection, id: &str) -> Result<Option<[f64; 3]>> {
    let options: Option<String> = conn
        .prepare_cached(
            "SELECT json_extract(s.meta, '$.import_options') FROM assets a
               JOIN asset_links l ON l.from_id IN (a.id, json_extract(a.meta, '$.piece_of')) AND l.rel = 'options'
               JOIN assets s ON s.id = l.to_id
              WHERE a.id = ?1 ORDER BY l.from_id = a.id DESC LIMIT 1",
        )?
        .query_row([id], |r| r.get(0))
        .optional()?
        .flatten();
    Ok(options.and_then(|o| parse(o.as_bytes())).as_ref().and_then(resized))
}

/// How a scale is written in the kind of a picture or measurement made at it (`*0.75`, `*1x2x1`), so one made at
/// another scale is made again; empty for none.
pub(crate) fn kind_suffix(scale: Option<[f64; 3]>) -> String {
    let Some(xyz) = scale else { return String::new() };
    let [x, y, z] = xyz.map(|n| n.to_string());
    if x == y && y == z { format!("*{x}") } else { format!("*{x}x{y}x{z}") }
}

thread_local! {
    /// The scale the models this thread draws or measures are used at, while [`scaled`] runs.
    static SCALE: Cell<Option<[f64; 3]>> = const { Cell::new(None) };
}

/// Run `f` with the models this thread draws (see `analyze::models::drawable`) at the size they're used at.
pub(crate) fn scaled<R>(scale: Option<[f64; 3]>, f: impl FnOnce() -> R) -> R {
    struct Restore(Option<[f64; 3]>);
    impl Drop for Restore {
        fn drop(&mut self) {
            SCALE.set(self.0);
        }
    }
    let _restore = Restore(SCALE.replace(scale));
    f()
}

/// The scale the models this thread draws are used at.
pub(crate) fn current_scale() -> Option<[f64; 3]> {
    SCALE.get()
}

/// A GLB with its scenes scaled by `scale`: each scene's root nodes go under one node that scales them. The scale is
/// along the file's own axes, as an engine reading the options applies it, so a pack's `facing` turns the model after
/// (`facing` is the turn the GLB has yet to have, not one it has already).
pub(crate) fn scale_glb(glb: &[u8], scale: [f64; 3], facing: hoard_core::Facing) -> Result<Vec<u8>> {
    let (doc, bin) = crate::formats::read_glb(glb)?;
    let Value::Object(mut doc) = doc else { anyhow::bail!("the GLB's JSON isn't an object") };
    let scenes = doc.get("scenes").and_then(Value::as_array).map_or(0, Vec::len);
    for s in 0..scenes {
        let roots = doc["scenes"][s]["nodes"].take();
        if roots.as_array().is_none_or(Vec::is_empty) {
            doc["scenes"][s]["nodes"] = roots;
            continue;
        }
        let Some(nodes) = doc.entry("nodes").or_insert_with(|| Value::Array(Vec::new())).as_array_mut() else {
            anyhow::bail!("the GLB's nodes aren't a list");
        };
        nodes.push(json!({ "name": "Import scale", "children": roots, "scale": scale }));
        let root = nodes.len() - 1;
        doc["scenes"][s]["nodes"] = json!([root]);
    }
    crate::meshes::turn(&mut doc, facing);
    crate::glbfiles::write_glb(&doc, &bin)
}

/// A model's meta as it's shown, given the options of its sidecar: `import_options` holds them, and where they scale
/// it, `dimensions` is its size as used and `file_dimensions` its size as the file has it.
pub(crate) fn apply(meta: &mut Map<String, Value>, options: Map<String, Value>) {
    if let Some(s) = resized(&options)
        && let Some(Value::Array(d)) = meta.get("dimensions")
        && let [Some(x), Some(y), Some(z)] = [d.first(), d.get(1), d.get(2)].map(|v| v.and_then(Value::as_f64))
    {
        let file = meta["dimensions"].clone();
        meta.insert("file_dimensions".into(), file);
        meta.insert("dimensions".into(), json!([x * s[0], y * s[1], z * s[2]]));
    }
    meta.insert("import_options".into(), Value::Object(options));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sidecar_is_named_after_a_model() {
        assert_eq!(model_of("Props/crate.glb.import"), Some("Props/crate.glb"));
        assert_eq!(model_of("rock.GLTF.IMPORT"), Some("rock.GLTF"));
        assert_eq!(model_of("Props/crate.fbx.import"), Some("Props/crate.fbx"));
        // Godot's sidecars of pictures and sounds, and a file named only `.import`.
        assert_eq!(model_of("icon.png.import"), None);
        assert_eq!(model_of("hit.wav.import"), None);
        assert_eq!(model_of(".import"), None);
        assert_eq!(model_of("crate.import"), None);
    }

    #[test]
    fn kiwicat_options_are_a_json_object_and_godot_s_are_not() {
        let kiwicat = br#"{ "origin": "source", "scale": 1, "doubleSided": "source", "lod0": { "ratio": 1 } }"#;
        let options = parse(kiwicat).unwrap();
        assert_eq!(options["origin"], "source");
        assert!(parse(b"\xEF\xBB\xBF{\"scale\": 0.75}").is_some(), "a byte-order mark");
        let godot =
            b"[remap]\n\nimporter=\"scene\"\ntype=\"PackedScene\"\npath=\"res://.godot/imported/crate.glb-1.scn\"\n";
        assert!(parse(godot).is_none());
        assert!(parse(b"[1, 2]").is_none(), "an array isn't options");
        assert!(parse(b"").is_none());
    }

    #[test]
    fn only_a_sidecar_beside_its_model_is_kept() {
        let dir = tempfile::tempdir().unwrap();
        let sidecar = dir.path().join("crate.glb.import");
        std::fs::write(&sidecar, br#"{"scale": 0.75}"#).unwrap();
        assert!(!is_sidecar(&sidecar, "crate.glb.import"), "no model beside it");
        std::fs::write(dir.path().join("crate.glb"), b"glTF").unwrap();
        assert!(is_sidecar(&sidecar, "crate.glb.import"));
        std::fs::write(&sidecar, b"[remap]\nimporter=\"scene\"\n").unwrap();
        assert!(!is_sidecar(&sidecar, "crate.glb.import"), "Godot's");
    }

    /// One named after the model in another case names nothing everything after matches by path, on any system.
    #[test]
    fn a_sidecar_names_its_model_case_and_all() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::write(dir.path().join("crate.gltf"), b"{}").unwrap();
        let sidecar = dir.path().join("Crate.GLTF.import");
        std::fs::write(&sidecar, br#"{"scale": 0.75}"#).unwrap();
        assert!(!is_sidecar(&sidecar, "Crate.GLTF.import"));
        let sidecar = dir.path().join("crate.gltf.import");
        std::fs::write(&sidecar, br#"{"scale": 0.75}"#).unwrap();
        assert!(is_sidecar(&sidecar, "crate.gltf.import"));
    }

    #[test]
    fn scale_is_one_number_or_three() {
        let of = |v: Value| scale(v.as_object().unwrap());
        assert_eq!(of(json!({ "scale": 0.75 })), Some([0.75; 3]));
        assert_eq!(of(json!({ "scale": 2 })), Some([2.0; 3]));
        assert_eq!(of(json!({ "scale": [1, 2, 3] })), Some([1.0, 2.0, 3.0]));
        assert_eq!(of(json!({ "scale": 0 })), None);
        assert_eq!(of(json!({ "scale": -1 })), None);
        assert_eq!(of(json!({ "scale": "big" })), None);
        assert_eq!(of(json!({ "origin": "source" })), None);
    }

    #[test]
    fn a_model_s_options_go_with_it_and_out_of_the_grid() {
        use rusqlite::params;
        let c = crate::db::test_library();
        c.execute("INSERT INTO packs (id, name, status, created_at) VALUES ('p', 'Rocks', 'ready', 'x')", []).unwrap();
        let add = |id: &str, path: &str, ext: &str, kind: &str, meta: Value| {
            c.execute("INSERT INTO blobs (hash, size, created_at) VALUES (?1, 1, 'x')", [id]).unwrap();
            c.execute(
                "INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, category, meta, created_at, updated_at)
                 VALUES (?1, 'p', ?1, ?2, ?1, ?3, ?4, '', ?5, 'x', 'x')",
                params![id, path, ext, kind, meta.to_string()],
            )
            .unwrap();
        };
        add("rock", "Rocks/rock.glb", "glb", "model", json!({ "dimensions": [1.0, 0.5, 2.0] }));
        add("opts", "Rocks/rock.glb.import", "import", "data", json!({ "import_options": { "scale": 0.75 } }));
        add("other", "Rocks/pebble.glb", "glb", "model", json!({ "dimensions": [1.0, 1.0, 1.0] }));
        // A piece cut from the rock, and a rigged model filed as an animation with options of its own.
        add(
            "chip",
            "Rocks/rock.glb#chip",
            "glb",
            "model",
            json!({ "dimensions": [0.5, 0.25, 0.5], "piece_of": "rock" }),
        );
        add("golem", "Rocks/golem.fbx", "fbx", "animation", json!({ "dimensions": [1.0, 2.0, 1.0] }));
        add("golem-opts", "Rocks/golem.fbx.import", "import", "data", json!({ "import_options": { "scale": 0.5 } }));
        crate::links::link_pack(&c, "p", &std::collections::HashMap::new()).unwrap();

        let rock = crate::db::get_asset(&c, "rock").unwrap().unwrap();
        assert_eq!(rock.meta["dimensions"], json!([0.75, 0.375, 1.5]), "listed at the size it's used");
        assert_eq!(rock.meta["file_dimensions"], json!([1.0, 0.5, 2.0]));
        assert_eq!(rock.meta["import_options"]["scale"], 0.75);
        assert!(rock.links.iter().any(|l| l.id == "opts" && l.rel == hoard_core::LinkRel::Options));
        assert_eq!(scale_of(&c, "rock").unwrap(), Some([0.75; 3]), "measured at it");
        assert_eq!(scale_of(&c, "other").unwrap(), None);
        let pebble = crate::db::get_asset(&c, "other").unwrap().unwrap();
        assert!(pebble.meta.get("import_options").is_none(), "only the model it's named after");
        let chip = crate::db::get_asset(&c, "chip").unwrap().unwrap();
        assert_eq!(chip.meta["dimensions"], json!([0.375, 0.1875, 0.375]), "a piece is used at its model's scale");
        assert_eq!(scale_of(&c, "chip").unwrap(), Some([0.75; 3]));
        let golem = crate::db::get_asset(&c, "golem").unwrap().unwrap();
        assert_eq!(golem.meta["dimensions"], json!([0.5, 1.0, 0.5]), "a rigged model filed as an animation too");
        assert_eq!(scale_of(&c, "golem").unwrap(), Some([0.5; 3]));

        let files = crate::db::bundle_files(&c, &crate::db::dependency_closure(&c, "rock", false).unwrap()).unwrap();
        let paths: Vec<&str> = files.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(paths, ["Rocks/rock.glb", "Rocks/rock.glb.import"], "goes back beside it under its own name");

        let q = hoard_core::SearchQuery { hide_supporting: true, ..Default::default() };
        let shown: Vec<String> =
            crate::db::search_ranked(&c, &q, false, None).unwrap().items.into_iter().map(|a| a.id).collect();
        assert!(!shown.contains(&"opts".to_owned()), "hidden from the grid: {shown:?}");
        // A model cut into pieces shows as its pieces.
        assert!(shown.contains(&"chip".to_owned()));
        let found = crate::db::search_ranked(&c, &q, false, None).unwrap().items;
        let chip = found.iter().find(|a| a.id == "chip").unwrap();
        assert_eq!(chip.meta["dimensions"], json!([0.375, 0.1875, 0.375]), "and in a search's results");
    }

    #[test]
    fn a_glb_is_scaled_under_one_node() {
        let bin = [0f32, 0., 0., 1., 0., 0., 0., 1., 1.].iter().flat_map(|f| f.to_le_bytes()).collect::<Vec<u8>>();
        let doc = json!({
            "asset": { "version": "2.0" },
            "buffers": [{ "byteLength": bin.len() }],
            "bufferViews": [{ "buffer": 0, "byteOffset": 0, "byteLength": bin.len() }],
            "accessors": [{ "bufferView": 0, "componentType": 5126, "count": 3, "type": "VEC3",
                            "min": [0, 0, 0], "max": [1, 1, 1] }],
            "meshes": [{ "primitives": [{ "attributes": { "POSITION": 0 } }] }],
            "nodes": [{ "mesh": 0 }], "scenes": [{ "nodes": [0] }], "scene": 0
        });
        let glb = crate::glbfiles::write_glb(doc.as_object().unwrap(), &bin).unwrap();
        let scaled = scale_glb(&glb, [0.75; 3], hoard_core::Facing::default()).unwrap();
        let (out, out_bin) = crate::formats::read_glb(&scaled).unwrap();
        assert_eq!(out["scenes"][0]["nodes"], json!([1]));
        assert_eq!(out["nodes"][1]["scale"], json!([0.75, 0.75, 0.75]));
        assert_eq!(out["nodes"][1]["children"], json!([0]));
        assert_eq!(out_bin[..bin.len()], bin[..], "the geometry as it was");

        // A pack's facing turns it after the scale, so a scale of 2 along the file's y stretches what the file calls
        // up, whichever way the pack's facing then stands it.
        let tipped = hoard_core::Facing::new(0, 90);
        let turned = scale_glb(&glb, [1.0, 2.0, 1.0], tipped).unwrap();
        let (out, _) = crate::formats::read_glb(&turned).unwrap();
        assert_eq!(out["scenes"][0]["nodes"], json!([2]));
        assert_eq!(out["nodes"][2]["name"], "Facing");
        assert_eq!(out["nodes"][2]["rotation"], json!(tipped.quaternion()));
        assert_eq!(out["nodes"][2]["children"], json!([1]));
        assert_eq!(out["nodes"][1]["scale"], json!([1.0, 2.0, 1.0]));
        assert_eq!(out["nodes"][1]["children"], json!([0]));
        assert_eq!(kind_suffix(Some([0.75; 3])), "*0.75");
        assert_eq!(kind_suffix(Some([1.0, 2.0, 1.0])), "*1x2x1");
        assert_eq!(kind_suffix(None), "");
    }

    #[test]
    fn the_listed_size_is_the_size_it_is_used_at() {
        let mut meta = json!({ "dimensions": [1.0, 2.0, 0.5] }).as_object().unwrap().clone();
        apply(&mut meta, json!({ "scale": 0.75, "origin": "source" }).as_object().unwrap().clone());
        assert_eq!(meta["dimensions"], json!([0.75, 1.5, 0.375]));
        assert_eq!(meta["file_dimensions"], json!([1.0, 2.0, 0.5]));
        assert_eq!(meta["import_options"]["origin"], "source");

        let mut plain = json!({ "dimensions": [1.0, 2.0, 0.5] }).as_object().unwrap().clone();
        apply(&mut plain, json!({ "scale": 1 }).as_object().unwrap().clone());
        assert_eq!(plain["dimensions"], json!([1.0, 2.0, 0.5]));
        assert!(plain.get("file_dimensions").is_none(), "no scale, no second size");
    }
}
