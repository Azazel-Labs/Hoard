use super::*;
use crate::db::{get_pack, open, pack_facing};

const SCHEMA_VERSION: i64 = BASELINE_VERSION + MIGRATIONS.len() as i64;

fn backups_in(dir: &Path) -> Vec<String> {
    let mut names: Vec<String> =
        std::fs::read_dir(dir).map_or_default(|rd| rd.filter_map(|e| e.ok()?.file_name().into_string().ok()).collect());
    names.sort();
    names
}

/// A database as the first published release left it: the baseline schema, with a pack in it.
fn baseline_db(dir: &Path) -> Connection {
    let mut conn = Connection::open(dir.join("hoard.db")).unwrap();
    migrate(&mut conn, &dir.join("backups"), &[]).unwrap();
    conn.execute(
        "INSERT INTO packs (id, name, status, created_at) VALUES ('p1', 'Forest', 'ready', '2026-11-11T00:00:00Z')",
        [],
    )
    .unwrap();
    conn
}

#[test]
fn fresh_database_gets_the_whole_schema_without_a_backup() {
    let dir = tempfile::tempdir().unwrap();
    let pool = open(&dir.path().join("hoard.db"), &dir.path().join("backups")).unwrap();
    assert_eq!(user_version(&pool.get().unwrap()).unwrap(), SCHEMA_VERSION);
    assert_eq!(backups_in(&dir.path().join("backups")), Vec::<String>::new());
}

/// The real migration list applies cleanly to a baseline database and keeps its data. When you add a step to
/// MIGRATIONS, extend this with a check that the data you care about survived it.
#[test]
fn baseline_database_upgrades_to_current() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    // a1 was described by the AI, a2 by its file, a3 by a person. Blobs don't matter here.
    conn.execute_batch(
        "PRAGMA foreign_keys = OFF;
             INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, description, human_edited,
                                 created_at, updated_at) VALUES
               ('a1', 'p1', 'h1', 'a1.wav', 'a1', 'wav', 'audio', 'Birds at dawn.', 0, 'x', 'x'),
               ('a2', 'p1', 'h2', 'a2.wav', 'a2', 'wav', 'audio', 'Recorded in Kent.', 0, 'x', 'x'),
               ('a3', 'p1', 'h3', 'a3.wav', 'a3', 'wav', 'audio', 'My favorite.', 1, 'x', 'x');
             INSERT INTO asset_tags (asset_id, tag, source, confidence) VALUES ('a1', 'forest', 'llm', 0.6);",
    )
    .unwrap();
    migrate(&mut conn, &dir.path().join("backups"), MIGRATIONS).unwrap();
    assert_eq!(user_version(&conn).unwrap(), SCHEMA_VERSION);
    let source: String =
        conn.query_row("SELECT source FROM asset_tags WHERE asset_id = 'a1'", [], |r| r.get(0)).unwrap();
    assert_eq!(source, "ai");
    let descriptions = |id: &str| -> (Option<String>, Option<String>, Option<String>) {
        conn.query_row("SELECT description, source_description, ai_description FROM assets WHERE id = ?1", [id], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?))
        })
        .unwrap()
    };
    assert_eq!(descriptions("a1"), (None, None, Some("Birds at dawn.".into())));
    assert_eq!(descriptions("a2"), (None, Some("Recorded in Kent.".into()), None));
    assert_eq!(descriptions("a3"), (Some("My favorite.".into()), None, None));
    let name: String = conn.query_row("SELECT name FROM packs WHERE id = 'p1'", [], |r| r.get(0)).unwrap();
    assert_eq!(name, "Forest");
    let settings: i64 = conn.query_row("SELECT COUNT(*) FROM settings", [], |r| r.get(0)).unwrap();
    assert_eq!(settings, 0);
}

/// Models whose files say they have no clips, or no skin, lose the animated or rigged their folders gave them.
#[test]
fn folder_guesses_the_file_contradicts_are_taken_back() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..49]).unwrap();
    conn.execute_batch(
        "PRAGMA foreign_keys = OFF;
             INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, meta, created_at, updated_at) VALUES
               ('cap', 'p1', 'h1', 'Animated/cap.fbx', 'cap', 'fbx', 'model',
                '{\"has_animation\":false,\"has_deformers\":false}', 'x', 'x'),
               ('body', 'p1', 'h2', 'Animated/body.fbx', 'body', 'fbx', 'model',
                '{\"has_animation\":false,\"has_deformers\":true}', 'x', 'x'),
               ('door', 'p1', 'h3', 'Animated/door.glb', 'door', 'glb', 'model', '{\"animations\":1}', 'x', 'x'),
               ('src', 'p1', 'h4', 'Animated/src.blend', 'src', 'blend', 'model', '{}', 'x', 'x');
             INSERT INTO asset_tags (asset_id, tag, source, confidence) VALUES
               ('cap', 'animated', 'rule', 0.6), ('cap', 'rigged', 'rule', 0.6), ('body', 'animated', 'rule', 0.6),
               ('body', 'rigged', 'meta', 0.9), ('door', 'animated', 'rule', 0.6), ('src', 'animated', 'rule', 0.6);
             INSERT INTO assets_fts (asset_id, name, tags) VALUES ('cap', 'cap', 'animated rigged');",
    )
    .unwrap();
    migrate(&mut conn, &dir.path().join("backups"), MIGRATIONS).unwrap();
    let tags = |id: &str| -> String {
        conn.query_row(
            "SELECT COALESCE(group_concat(tag, ','), '')
                   FROM (SELECT tag FROM asset_tags WHERE asset_id = ?1 ORDER BY tag)",
            [id],
            |r| r.get(0),
        )
        .unwrap()
    };
    assert_eq!(tags("cap"), "");
    assert_eq!(tags("body"), "rigged");
    assert_eq!(tags("door"), "animated");
    assert_eq!(tags("src"), "animated");
    let stale: i64 =
        conn.query_row("SELECT count(*) FROM assets_fts WHERE assets_fts MATCH 'animated'", [], |r| r.get(0)).unwrap();
    assert_eq!(stale, 0);
}

/// Sounds named after a title that was only a number are named after their files instead, unless someone named
/// them, and a title in letters no number could be stays.
#[test]
fn names_that_are_only_a_number_become_the_file_name() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..54]).unwrap();
    conn.execute_batch(
        "PRAGMA foreign_keys = OFF;
             INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, meta, created_at, updated_at,
                                 human_edited) VALUES
               ('a', 'p1', 'h1', 'OGG/footstep00.ogg', '1', 'ogg', 'audio', '{}', 'x', 'x', 0),
               ('b', 'p1', 'h2', 'Door_Creak-2.WAV', '07', 'wav', 'audio', '{}', 'x', 'x', 0),
               ('c', 'p1', 'h3', 'OGG/footstep01.ogg', '2', 'ogg', 'audio', '{}', 'x', 'x', 1),
               ('d', 'p1', 'h4', 'rain.ogg', '雨', 'ogg', 'audio', '{}', 'x', 'x', 0),
               ('e', 'p1', 'h5', '01.ogg', '1', 'ogg', 'audio', '{}', 'x', 'x', 0);
             INSERT INTO assets_fts (asset_id, name) VALUES ('a', '1');",
    )
    .unwrap();
    migrate(&mut conn, &dir.path().join("backups"), MIGRATIONS).unwrap();
    let name =
        |id: &str| -> String { conn.query_row("SELECT name FROM assets WHERE id = ?1", [id], |r| r.get(0)).unwrap() };
    assert_eq!(name("a"), "Footstep 00");
    assert_eq!(name("b"), "Door creak 2");
    assert_eq!(name("c"), "2");
    assert_eq!(name("d"), "雨");
    assert_eq!(name("e"), "1");
    let found: String =
        conn.query_row("SELECT asset_id FROM assets_fts WHERE assets_fts MATCH 'footstep'", [], |r| r.get(0)).unwrap();
    assert_eq!(found, "a");
}

/// Favorites keep their stars across the table's new name, and drawings become vector art, taken by the
/// locations that took them as textures.
#[test]
fn favorites_and_vector_art_survive_their_upgrades() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    // Through 42 (the list starts at 9), before favorites were renamed.
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..34]).unwrap();
    conn.execute_batch(
        "PRAGMA foreign_keys = OFF;
             INSERT INTO users (id, username, password_hash, created_at) VALUES (1, 'ann', '', 'x');
             INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, category, created_at, updated_at) VALUES
               ('svg', 'p1', 'h1', 'icon.svg', 'icon', 'svg', 'texture', 'textures', 'x', 'x'),
               ('png', 'p1', 'h2', 'icon.png', 'icon', 'png', 'texture', 'textures', 'x', 'x');
             INSERT INTO asset_tags (asset_id, tag, source, confidence) VALUES
               ('svg', 'kind:texture', 'meta', 1.0), ('png', 'kind:texture', 'meta', 1.0);
             INSERT INTO favourites (user_id, asset_id, added_at) VALUES (1, 'svg', 'x');
             INSERT INTO locations (name, mode, path, kinds, created_at) VALUES
               ('Pictures', 'managed', '/p', '[\"texture\"]', 'x'), ('Sounds', 'managed', '/s', '[\"audio\"]', 'x');",
    )
    .unwrap();
    migrate(&mut conn, &dir.path().join("backups"), MIGRATIONS).unwrap();
    let row = |id: &str| -> (String, String, String) {
        conn.query_row(
            "SELECT kind, category, (SELECT group_concat(tag) FROM asset_tags WHERE asset_id = a.id)
                   FROM assets a WHERE id = ?1",
            [id],
            |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
        )
        .unwrap()
    };
    assert_eq!(row("svg"), ("vector".into(), "vector".into(), "kind:vector".into()));
    assert_eq!(row("png"), ("texture".into(), "textures".into(), "kind:texture".into()));
    let found: String =
        conn.query_row("SELECT asset_id FROM assets_fts WHERE assets_fts MATCH 'vector'", [], |r| r.get(0)).unwrap();
    assert_eq!(found, "svg");
    let kinds: Vec<String> = conn
        .prepare("SELECT kinds FROM locations ORDER BY id")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    assert_eq!(kinds, [r#"["texture","vector"]"#, r#"["audio"]"#]);
    let stars: i64 = conn.query_row("SELECT COUNT(*) FROM favorites WHERE asset_id = 'svg'", [], |r| r.get(0)).unwrap();
    assert_eq!(stars, 1);
}

/// Packs with ASCII FBX or 3DS files are read again; FBX files Blender refused are converted again, and the 3DS
/// failures go, since Blender isn't asked about 3DS any more.
#[test]
fn ascii_fbx_and_3ds_packs_are_read_again() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..37]).unwrap();
    conn.execute_batch(
        "PRAGMA foreign_keys = OFF;
             INSERT INTO packs (id, name, status, created_at) VALUES
               ('kit', 'Space Kit', 'ready', 'x'), ('iso', 'Isometric', 'ready', 'x'), ('obj', 'Plain', 'ready', 'x');
             INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, meta, created_at, updated_at) VALUES
               ('a', 'kit', 'h1', 'Models/station.fbx', 'station', 'fbx', 'model', '{\"fbx_ascii\":true}', 'x', 'x'),
               ('b', 'iso', 'h2', 'car.3ds', 'car', '3ds', 'model', '{}', 'x', 'x'),
               ('c', 'obj', 'h3', 'rock.fbx', 'rock', 'fbx', 'model', '{}', 'x', 'x');
             INSERT INTO issues (key, kind, pack_id, subject, message, first_at, last_at) VALUES
               ('k1', 'convert', 'kit', 'Models/station.fbx', 'Blender exited', 'x', 'x'),
               ('k2', 'convert', 'iso', 'car.3ds', 'Blender exited', 'x', 'x');",
    )
    .unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..38]).unwrap();
    let jobs: Vec<(String, String)> = conn
        .prepare("SELECT kind, pack_id FROM jobs WHERE pack_id <> 'p1' ORDER BY pack_id, kind")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    let jobs: Vec<(&str, &str)> = jobs.iter().map(|(k, p)| (k.as_str(), p.as_str())).collect();
    assert_eq!(jobs, [("retag", "iso"), ("convert", "kit"), ("retag", "kit")]);
    let issues: Vec<String> =
        conn.prepare("SELECT subject FROM issues").unwrap().query_map([], |r| r.get(0)).unwrap().flatten().collect();
    assert_eq!(issues, ["Models/station.fbx"]);
}

/// Packs with images and a file that may be an atlas are looked through for sprites.
#[test]
fn packs_that_may_have_atlases_are_looked_through() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..38]).unwrap();
    conn.execute_batch(
        "PRAGMA foreign_keys = OFF;
             INSERT INTO packs (id, name, status, created_at) VALUES
               ('sheet', 'Sheets', 'ready', 'x'), ('docs', 'Notes', 'ready', 'x'), ('busy', 'Busy', 'ready', 'x');
             INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, meta, created_at, updated_at) VALUES
               ('a', 'sheet', 'h1', 'sheet.xml', 'sheet', 'xml', 'data', '{}', 'x', 'x'),
               ('b', 'sheet', 'h2', 'sheet.png', 'sheet', 'png', 'texture', '{}', 'x', 'x'),
               ('c', 'docs', 'h3', 'notes.json', 'notes', 'json', 'data', '{}', 'x', 'x'),
               ('d', 'busy', 'h4', 'a.atlas', 'a', 'atlas', 'data', '{}', 'x', 'x'),
               ('e', 'busy', 'h5', 'a.png', 'a', 'png', 'texture', '{}', 'x', 'x');
             INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
               VALUES ('ingest', 'busy', '{}', 'x', 'x', 'x');",
    )
    .unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..39]).unwrap();
    let jobs: Vec<(String, String)> = conn
        .prepare("SELECT kind, pack_id FROM jobs WHERE pack_id <> 'p1' ORDER BY pack_id, kind")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    let jobs: Vec<(&str, &str)> = jobs.iter().map(|(k, p)| (k.as_str(), p.as_str())).collect();
    assert_eq!(jobs, [("ingest", "busy"), ("materials", "sheet")]);
}

/// Packs with a glTF or GLB model that has no thumbnail are analyzed again, now meshopt-compressed ones are drawn.
#[test]
fn gltf_packs_without_thumbnails_are_read_again() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..39]).unwrap();
    conn.execute_batch(
            "PRAGMA foreign_keys = OFF;
             INSERT INTO packs (id, name, status, created_at) VALUES
               ('opt', 'Compressed', 'ready', 'x'), ('drawn', 'Drawn', 'ready', 'x'), ('clip', 'Clips', 'ready', 'x');
             INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, meta, thumb_hash, created_at, updated_at)
             VALUES
               ('a', 'opt', 'h1', 'ship.glb', 'ship', 'glb', 'model', '{}', NULL, 'x', 'x'),
               ('b', 'drawn', 'h2', 'rock.gltf', 'rock', 'gltf', 'model', '{}', 't2', 'x', 'x'),
               ('c', 'clip', 'h3', 'walk.glb', 'walk', 'glb', 'animation', '{}', NULL, 'x', 'x');",
        )
        .unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..40]).unwrap();
    let jobs: Vec<(String, String)> = conn
        .prepare("SELECT kind, pack_id FROM jobs WHERE pack_id <> 'p1' ORDER BY pack_id, kind")
        .unwrap()
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    let jobs: Vec<(&str, &str)> = jobs.iter().map(|(k, p)| (k.as_str(), p.as_str())).collect();
    assert_eq!(jobs, [("retag", "opt")]);
}

/// Blender's GLBs of formats Hoard reads itself are dropped, and the browser thumbnails drawn from them, or from
/// an OBJ, are drawn again; a .blend keeps its GLB and its conversion failures.
#[test]
fn blender_glbs_of_formats_hoard_reads_are_dropped() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..40]).unwrap();
    conn.execute_batch(
        "PRAGMA foreign_keys = OFF;
             INSERT INTO packs (id, name, status, created_at) VALUES
               ('astro', 'Astronaut', 'ready', 'x'), ('scene', 'Scenes', 'ready', 'x'), ('city', 'City', 'ready', 'x');
             INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, meta, thumb_source, created_at,
                                 updated_at) VALUES
               ('a', 'astro', 'h1', 'Astronaut.fbx', 'Astronaut', 'fbx', 'model', '{}', 'browser', 'x', 'x'),
               ('b', 'scene', 'h2', 'room.blend', 'room', 'blend', 'model', '{}', 'browser', 'x', 'x'),
               ('c', 'city', 'h3', 'road.obj', 'road', 'obj', 'model', '{}', 'browser-partial', 'x', 'x');
             INSERT INTO derivatives (asset_id, kind, blob_hash, created_at) VALUES
               ('a', 'glb', 'g1', 'x'), ('b', 'glb', 'g2', 'x');
             INSERT INTO issues (key, kind, pack_id, subject, message, first_at, last_at) VALUES
               ('k1', 'convert', 'astro', 'Helmet.FBX', 'Blender exited', 'x', 'x'),
               ('k2', 'convert', 'scene', 'hall.blend', 'Blender exited', 'x', 'x');",
    )
    .unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..41]).unwrap();
    let strings = |sql: &str| -> Vec<String> {
        conn.prepare(sql).unwrap().query_map([], |r| r.get(0)).unwrap().flatten().collect()
    };
    assert_eq!(strings("SELECT asset_id FROM derivatives"), ["b"]);
    assert_eq!(
        strings("SELECT id || ':' || coalesce(thumb_source, '-') FROM assets ORDER BY id"),
        ["a:-", "b:browser", "c:-"]
    );
    assert_eq!(
        strings("SELECT kind || ':' || pack_id FROM jobs WHERE pack_id <> 'p1' ORDER BY pack_id"),
        ["retag:astro", "retag:city"]
    );
    assert_eq!(strings("SELECT subject FROM issues"), ["hall.blend"]);
}

/// Packs with Unity materials or guessed textures are read again, and a browser thumbnail drawn with a guessed
/// texture on is drawn again.
#[test]
fn packs_with_unity_materials_or_guessed_textures_are_read_again() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..41]).unwrap();
    conn.execute_batch(
        "PRAGMA foreign_keys = OFF;
             INSERT INTO packs (id, name, status, created_at) VALUES
               ('unity', 'Unity', 'ready', 'x'), ('kit', 'Kit', 'ready', 'x'), ('plain', 'Plain', 'ready', 'x');
             INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, meta, thumb_source, created_at,
                                 updated_at) VALUES
               ('m', 'unity', 'h1', 'Wood.mat', 'Wood', 'mat', 'other', '{}', NULL, 'x', 'x'),
               ('s', 'kit', 'h2', 'stairs.fbx', 'stairs', 'fbx', 'model', '{}', 'browser', 'x', 'x'),
               ('t', 'kit', 'h3', 'stairs_0.png', 'stairs 0', 'png', 'texture', '{}', NULL, 'x', 'x'),
               ('c', 'plain', 'h4', 'crate.obj', 'crate', 'obj', 'model', '{}', 'browser', 'x', 'x');
             INSERT INTO asset_links (from_id, to_id, rel) VALUES ('s', 't', 'guess');",
    )
    .unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..42]).unwrap();
    let strings = |sql: &str| -> Vec<String> {
        conn.prepare(sql).unwrap().query_map([], |r| r.get(0)).unwrap().flatten().collect()
    };
    assert_eq!(
        strings("SELECT id || ':' || coalesce(thumb_source, '-') FROM assets WHERE kind = 'model' ORDER BY id"),
        ["c:browser", "s:-"]
    );
    assert_eq!(
        strings("SELECT kind || ':' || pack_id FROM jobs WHERE pack_id <> 'p1' ORDER BY pack_id"),
        ["retag:kit", "retag:unity"]
    );
}

/// Models that might have been painted with a texture found by name are drawn again, and their GLB downloads
/// made again.
#[test]
fn models_named_like_a_texture_are_drawn_again() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..42]).unwrap();
    conn.execute_batch(
        "PRAGMA foreign_keys = OFF;
             INSERT INTO packs (id, name, status, created_at) VALUES
               ('kit', 'Kit', 'ready', 'x'), ('plain', 'Plain', 'ready', 'x');
             INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, meta, created_at, updated_at) VALUES
               ('s', 'kit', 'h1', 'Kit3D/Models/Stairs.fbx', 'Stairs', 'fbx', 'model', '{}', 'x', 'x'),
               ('t', 'kit', 'h2', 'Kit2D/stairs_0.png', 'stairs 0', 'png', 'texture', '{}', 'x', 'x'),
               ('c', 'plain', 'h3', 'crate.obj', 'crate', 'obj', 'model', '{}', 'x', 'x'),
               ('w', 'plain', 'h4', 'wood.png', 'wood', 'png', 'texture', '{}', 'x', 'x');
             INSERT INTO derivatives (asset_id, kind, blob_hash, created_at) VALUES
               ('s', 'as:glb:0', 'g1', 'x'), ('s', 'as:stl:0', 'g2', 'x'), ('c', 'as:glb:0', 'g3', 'x');",
    )
    .unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..43]).unwrap();
    let strings = |sql: &str| -> Vec<String> {
        conn.prepare(sql).unwrap().query_map([], |r| r.get(0)).unwrap().flatten().collect()
    };
    assert_eq!(
        strings("SELECT asset_id || ':' || kind FROM derivatives ORDER BY asset_id, kind"),
        ["c:as:glb:0", "s:as:stl:0"]
    );
    assert_eq!(strings("SELECT kind || ':' || pack_id FROM jobs WHERE pack_id <> 'p1'"), ["retag:kit"]);
}

/// Packs with `.mtl` files look for materials again.
#[test]
fn packs_with_mtl_files_look_for_materials_again() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..43]).unwrap();
    conn.execute_batch(
        "PRAGMA foreign_keys = OFF;
             INSERT INTO packs (id, name, status, created_at) VALUES
               ('city', 'City', 'ready', 'x'), ('plain', 'Plain', 'ready', 'x');
             INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, meta, created_at, updated_at) VALUES
               ('m', 'city', 'h1', 'road.mtl', 'road', 'mtl', 'material', '{}', 'x', 'x'),
               ('w', 'plain', 'h2', 'wood.png', 'wood', 'png', 'texture', '{}', 'x', 'x');",
    )
    .unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..44]).unwrap();
    let jobs: Vec<String> = conn
        .prepare("SELECT kind || ':' || pack_id FROM jobs WHERE pack_id <> 'p1'")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .flatten()
        .collect();
    assert_eq!(jobs, ["materials:city"]);
}

/// Packs with Unity `.mat` files look for materials again, unless already about to.
#[test]
fn packs_with_unity_materials_look_for_materials_again() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..44]).unwrap();
    conn.execute_batch(
        "PRAGMA foreign_keys = OFF;
             INSERT INTO packs (id, name, status, created_at) VALUES
               ('kit', 'Kit', 'ready', 'x'), ('busy', 'Busy', 'ready', 'x'), ('plain', 'Plain', 'ready', 'x');
             INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, meta, created_at, updated_at) VALUES
               ('m', 'kit', 'h1', 'Wood.mat', 'Wood', 'mat', 'other', '{}', 'x', 'x'),
               ('b', 'busy', 'h2', 'Rock.mat', 'Rock', 'mat', 'other', '{}', 'x', 'x'),
               ('w', 'plain', 'h3', 'wood.png', 'wood', 'png', 'texture', '{}', 'x', 'x');
             INSERT INTO jobs (kind, pack_id, payload, status, run_after, created_at, updated_at)
               VALUES ('materials', 'busy', '{}', 'queued', 'x', 'x', 'x');",
    )
    .unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..45]).unwrap();
    let jobs: Vec<String> = conn
        .prepare("SELECT kind || ':' || pack_id FROM jobs WHERE pack_id <> 'p1' ORDER BY id")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .flatten()
        .collect();
    assert_eq!(jobs, ["materials:busy", "materials:kit"]);
    conn.execute("INSERT INTO unity_remaps VALUES ('kit', 'Crate.fbx', 'lambert2', 'g')", []).unwrap();
}

/// Every 3D viewer and GLB download is made again, and models that might have been painted with a texture found
/// by name are drawn again.
#[test]
fn viewers_and_glbs_are_made_again_and_guessed_models_drawn_again() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..45]).unwrap();
    conn.execute_batch(
        "PRAGMA foreign_keys = OFF;
             INSERT INTO packs (id, name, status, created_at) VALUES
               ('kit', 'Kit', 'ready', 'x'), ('plain', 'Plain', 'ready', 'x');
             INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, meta, created_at, updated_at) VALUES
               ('s', 'kit', 'h1', 'Kit3D/Models/Stairs.fbx', 'Stairs', 'fbx', 'model', '{}', 'x', 'x'),
               ('t', 'kit', 'h2', 'Kit2D/stairs_0.png', 'stairs 0', 'png', 'texture', '{}', 'x', 'x'),
               ('c', 'plain', 'h3', 'tree.glb', 'tree', 'glb', 'model', '{}', 'x', 'x'),
               ('w', 'plain', 'h4', 'wood.png', 'wood', 'png', 'texture', '{}', 'x', 'x');
             INSERT INTO derivatives (asset_id, kind, blob_hash, created_at) VALUES
               ('s', 'as:glb:0:glb', 'g1', 'x'), ('s', 'as:stl:0:stl', 'g2', 'x'), ('c', 'as:view:0:glb', 'g3', 'x'),
               ('w', 'as:webp:0:webp', 'g4', 'x');",
    )
    .unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..46]).unwrap();
    let strings = |sql: &str| -> Vec<String> {
        conn.prepare(sql).unwrap().query_map([], |r| r.get(0)).unwrap().flatten().collect()
    };
    assert_eq!(
        strings("SELECT asset_id || ':' || kind FROM derivatives ORDER BY asset_id, kind"),
        ["s:as:stl:0:stl", "w:as:webp:0:webp"]
    );
    assert_eq!(strings("SELECT kind || ':' || pack_id FROM jobs WHERE pack_id <> 'p1'"), ["retag:kit"]);
}

#[test]
fn stl_models_are_drawn_again_standing_up() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..46]).unwrap();
    conn.execute_batch(
        "PRAGMA foreign_keys = OFF;
             INSERT INTO packs (id, name, status, created_at) VALUES
               ('print', 'Print', 'ready', 'x'), ('plain', 'Plain', 'ready', 'x');
             INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, meta, created_at, updated_at) VALUES
               ('s', 'print', 'h1', 'bracket.stl', 'bracket', 'stl', 'model', '{}', 'x', 'x'),
               ('c', 'plain', 'h3', 'tree.glb', 'tree', 'glb', 'model', '{}', 'x', 'x');
             INSERT INTO derivatives (asset_id, kind, blob_hash, created_at) VALUES
               ('s', 'as:glb:0:glb', 'g1', 'x'), ('s', 'as:view:0:glb', 'g2', 'x'), ('c', 'as:view:0:glb', 'g3', 'x');",
    )
    .unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..47]).unwrap();
    let strings = |sql: &str| -> Vec<String> {
        conn.prepare(sql).unwrap().query_map([], |r| r.get(0)).unwrap().flatten().collect()
    };
    assert_eq!(strings("SELECT asset_id || ':' || kind FROM derivatives"), ["c:as:view:0:glb"]);
    assert_eq!(strings("SELECT kind || ':' || pack_id FROM jobs WHERE pack_id <> 'p1'"), ["retag:print"]);
}

#[test]
fn packs_face_their_models_forward_until_turned() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..48]).unwrap();
    assert!(pack_facing(&conn, "p1").unwrap().is_upright());
    conn.execute("UPDATE packs SET model_turn = 180, model_tilt = 270 WHERE id = 'p1'", []).unwrap();
    assert_eq!(pack_facing(&conn, "p1").unwrap(), hoard_core::Facing { turn: 180, tilt: 270 });
    // A pack's card counts what it holds from what later steps keep.
    migrate(&mut conn, &dir.path().join("backups"), MIGRATIONS).unwrap();
    assert_eq!(get_pack(&conn, "p1").unwrap().unwrap().facing.turn, 180);
    assert!(pack_facing(&conn, "missing").unwrap().is_upright());
}

#[test]
fn upgrade_backs_up_then_applies_steps_in_order() {
    let dir = tempfile::tempdir().unwrap();
    let backups = dir.path().join("backups");
    let mut conn = baseline_db(dir.path());
    let steps = ["ALTER TABLE packs ADD COLUMN notes TEXT;", "UPDATE packs SET notes = 'from step 2';"];
    migrate(&mut conn, &backups, &steps).unwrap();

    assert_eq!(user_version(&conn).unwrap(), BASELINE_VERSION + 2);
    let notes: String = conn.query_row("SELECT notes FROM packs WHERE id = 'p1'", [], |r| r.get(0)).unwrap();
    assert_eq!(notes, "from step 2");

    let saved = backups_in(&backups);
    assert_eq!(saved.len(), 1);
    assert!(saved[0].starts_with(&format!("hoard-pre-upgrade-v{BASELINE_VERSION}-")), "{saved:?}");
    let snapshot = Connection::open(backups.join(&saved[0])).unwrap();
    assert_eq!(user_version(&snapshot).unwrap(), BASELINE_VERSION);

    // Already current: nothing to do, no new backup.
    migrate(&mut conn, &backups, &steps).unwrap();
    assert_eq!(backups_in(&backups).len(), 1);
}

#[test]
fn failing_step_rolls_back_and_keeps_earlier_steps() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    let steps = [
        "ALTER TABLE packs ADD COLUMN notes TEXT;",
        "ALTER TABLE packs ADD COLUMN rating INTEGER; ALTER TABLE no_such_table ADD COLUMN x TEXT;",
    ];
    let err = migrate(&mut conn, &dir.path().join("backups"), &steps).unwrap_err();
    assert!(format!("{err:#}").contains(&format!("schema version {}", BASELINE_VERSION + 2)), "{err:#}");

    assert_eq!(user_version(&conn).unwrap(), BASELINE_VERSION + 1);
    let cols: Vec<String> = conn
        .prepare("SELECT name FROM pragma_table_info('packs')")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    assert!(cols.contains(&"notes".to_owned()));
    assert!(!cols.contains(&"rating".to_owned()), "half of the failed step stuck: {cols:?}");
}

#[test]
fn database_from_a_newer_build_is_refused() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    conn.execute_batch(&format!("PRAGMA user_version = {}", SCHEMA_VERSION + 1)).unwrap();
    let err = migrate(&mut conn, &dir.path().join("backups"), MIGRATIONS).unwrap_err();
    assert!(err.to_string().contains("a newer Hoard has upgraded it"), "{err}");
}

#[test]
fn only_the_newest_upgrade_backups_are_kept() {
    let dir = tempfile::tempdir().unwrap();
    let backups = dir.path().join("backups");
    std::fs::create_dir_all(&backups).unwrap();
    std::fs::write(backups.join("hoard-20260101-000000.db"), b"manual backup").unwrap();
    let conn = baseline_db(dir.path());
    for i in 0..(KEEP_UPGRADE_BACKUPS + 2) {
        let stale = backups.join(format!("hoard-pre-upgrade-v1-2020010{i}-000000.db"));
        std::fs::write(&stale, b"old").unwrap();
        let t = std::time::SystemTime::UNIX_EPOCH + std::time::Duration::from_secs(1_000_000 + i as u64);
        std::fs::File::options().write(true).open(&stale).unwrap().set_modified(t).unwrap();
    }
    backup_before_upgrade(&conn, &backups, BASELINE_VERSION).unwrap();

    let left = backups_in(&backups);
    let upgrades: Vec<_> = left.iter().filter(|n| n.starts_with("hoard-pre-upgrade-")).collect();
    assert_eq!(upgrades.len(), KEEP_UPGRADE_BACKUPS, "{left:?}");
    assert!(upgrades.iter().any(|n| n.starts_with(&format!("hoard-pre-upgrade-v{BASELINE_VERSION}-"))));
    assert!(!left.contains(&"hoard-pre-upgrade-v1-20200100-000000.db".to_owned()), "oldest kept: {left:?}");
    assert!(left.contains(&"hoard-20260101-000000.db".to_owned()), "manual backups are never pruned");
}

/// Search index rows are found by number from then on: an asset's row is noted, rows of assets that are gone and
/// second rows of one are dropped, and deleting an asset, or its pack, takes its row with it.
#[test]
fn search_rows_are_kept_by_number() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    let numbered = MIGRATIONS.iter().position(|m| m.contains("ADD COLUMN fts_row")).unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..numbered]).unwrap();
    conn.execute_batch(
        "PRAGMA foreign_keys = OFF;
             INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, created_at, updated_at) VALUES
               ('rock', 'p1', 'h1', 'rock.png', 'rock', 'png', 'texture', 'x', 'x'),
               ('moss', 'p1', 'h2', 'moss.png', 'moss', 'png', 'texture', 'x', 'x'),
               ('bare', 'p1', 'h3', 'bare.png', 'bare', 'png', 'texture', 'x', 'x');
             INSERT INTO assets_fts (asset_id, name) VALUES ('rock', 'rock'), ('gone', 'gone'), ('moss', 'old moss'),
               ('moss', 'moss');",
    )
    .unwrap();
    migrate(&mut conn, &dir.path().join("backups"), MIGRATIONS).unwrap();
    conn.execute_batch("PRAGMA foreign_keys = ON").unwrap();
    let rows = |c: &Connection| -> Vec<(String, String)> {
        let mut stmt = c.prepare("SELECT asset_id, name FROM assets_fts ORDER BY asset_id").unwrap();
        stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?))).unwrap().collect::<rusqlite::Result<_>>().unwrap()
    };
    let pair = |a: &str, b: &str| (a.to_owned(), b.to_owned());
    assert_eq!(rows(&conn), [pair("moss", "moss"), pair("rock", "rock")]);
    let noted: i64 = conn.query_row("SELECT count(fts_row) FROM assets", [], |r| r.get(0)).unwrap();
    assert_eq!(noted, 2);

    // Reindexing replaces the row it has, or adds one; deleting takes it away.
    conn.execute("UPDATE assets SET name = 'boulder' WHERE id = 'rock'", []).unwrap();
    crate::db::reindex_asset(&conn, "rock").unwrap();
    crate::db::reindex_asset(&conn, "bare").unwrap();
    crate::db::reindex_asset(&conn, "bare").unwrap();
    assert_eq!(rows(&conn), [pair("bare", "bare"), pair("moss", "moss"), pair("rock", "boulder")]);
    conn.execute("DELETE FROM assets WHERE id = 'moss'", []).unwrap();
    assert_eq!(rows(&conn), [pair("bare", "bare"), pair("rock", "boulder")]);
    conn.execute("DELETE FROM packs WHERE id = 'p1'", []).unwrap();
    assert_eq!(rows(&conn), []);
}

/// A take a browser drew (on another character, or on nothing) has its file's picture back, to be drawn again; one the
/// server drew, and files that aren't takes, keep theirs.
#[test]
fn takes_drawn_by_a_browser_get_their_files_picture_back() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    let reset = MIGRATIONS.iter().position(|m| m.contains("take_of') IS NOT NULL AND thumb_source IN")).unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..reset]).unwrap();
    conn.execute_batch(
        "PRAGMA foreign_keys = OFF;
         INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, meta, thumb_hash, thumb_source,
                             created_at, updated_at) VALUES
           ('hero', 'p1', 'h1', 'hero.fbx', 'hero', 'fbx', 'model', '{}', 'hero-pic', 'browser', 'x', 'x'),
           ('kick', 'p1', 'h2', 'hero@Kick.glb', 'Kick', 'glb', 'animation', '{\"take_of\":\"hero\"}', 'blank', 'browser', 'x', 'x'),
           ('walk', 'p1', 'h3', 'hero@Walk.glb', 'Walk', 'glb', 'animation', '{\"take_of\":\"hero\"}', 'served', NULL, 'x', 'x');",
    )
    .unwrap();
    // Up to this step: a later one gives every model's browser drawing way (see the test after this one).
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..=reset]).unwrap();
    let thumb = |id: &str| -> (Option<String>, Option<String>) {
        conn.query_row("SELECT thumb_hash, thumb_source FROM assets WHERE id = ?1", [id], |r| {
            Ok((r.get(0)?, r.get(1)?))
        })
        .unwrap()
    };
    assert_eq!(thumb("kick"), (Some("hero-pic".into()), None));
    assert_eq!(thumb("walk"), (Some("served".into()), None));
    assert_eq!(thumb("hero"), (Some("hero-pic".into()), Some("browser".into())));
}

/// A model's thumbnail a browser drew gives way to the server's drawing (which draws a wrongly see-through surface
/// solid); other kinds' keep theirs.
#[test]
fn models_drawn_by_a_browser_are_drawn_again() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    let step = MIGRATIONS.iter().position(|m| m.contains("WHERE kind = 'model' AND thumb_source = 'browser'")).unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..step]).unwrap();
    conn.execute_batch(
        "PRAGMA foreign_keys = OFF;
         INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, meta, thumb_hash, thumb_source,
                             created_at, updated_at) VALUES
           ('box', 'p1', 'h1', 'box.glb', 'box', 'glb', 'model', '{}', 'box-pic', 'browser', 'x', 'x'),
           ('fx', 'p1', 'h2', 'fx.json', 'fx', 'json', 'animation', '{}', 'fx-pic', 'browser', 'x', 'x');",
    )
    .unwrap();
    migrate(&mut conn, &dir.path().join("backups"), MIGRATIONS).unwrap();
    let source = |id: &str| -> Option<String> {
        conn.query_row("SELECT thumb_source FROM assets WHERE id = ?1", [id], |r| r.get(0)).unwrap()
    };
    assert_eq!(source("box"), None);
    assert_eq!(source("fx"), Some("browser".into()));
}

#[test]
fn what_was_made_from_an_animated_fbx_is_made_again() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    let fix = MIGRATIONS.iter().position(|m| m.contains("as:thumb.avif:%")).unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..fix]).unwrap();
    // A character with clips, its take, a still FBX, a clip-less FBX animation's row and a GLB animation.
    conn.execute_batch(
        "PRAGMA foreign_keys = OFF;
         INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, meta, created_at, updated_at) VALUES
           ('hero', 'p1', 'h1', 'hero.fbx', 'hero', 'fbx', 'model', '{}', 'x', 'x'),
           ('run', 'p1', 'h2', 'hero@Run.glb', 'Run', 'glb', 'animation',
              '{\"take_of\":\"hero\",\"take\":\"Run\",\"take_from\":\"h1\"}', 'x', 'x'),
           ('crate', 'p1', 'h3', 'crate.fbx', 'crate', 'fbx', 'model', '{}', 'x', 'x'),
           ('wave', 'p1', 'h4', 'wave.fbx', 'wave', 'fbx', 'animation', '{}', 'x', 'x'),
           ('jump', 'p1', 'h5', 'jump.glb', 'jump', 'glb', 'animation', '{}', 'x', 'x');
         INSERT INTO rigs (asset_id, rig) VALUES
           ('hero', '{\"clips\":[{\"name\":\"Run\",\"secs\":1.0},{\"name\":\"Walk\",\"secs\":1.0}]}'),
           ('crate', '{\"clips\":[]}'),
           ('wave', '{\"clips\":[{\"name\":\"Wave\",\"secs\":2.0}]}'),
           ('jump', '{\"clips\":[{\"name\":\"Jump\",\"secs\":1.0}]}');
         INSERT INTO derivatives (asset_id, kind, blob_hash, created_at) VALUES
           ('hero', 'as:view:0:glb', 'd1', 'x'), ('hero', 'as:glb~0~0~n:0', 'd2', 'x'),
           ('hero', 'as:thumb.avif:abc', 'd3', 'x'),
           ('crate', 'as:view:0:glb', 'd4', 'x'),
           ('wave', 'as:view:0:glb', 'd5', 'x'), ('wave', 'as:clip:0', 'd6', 'x'),
           ('wave', 'motion', 'd7', 'x'), ('wave', 'still', 'd8', 'x'),
           ('run', 'as:view:0:glb', 'd9', 'x'), ('run', 'motion', 'd10', 'x'),
           ('jump', 'as:view:0:glb', 'd11', 'x'), ('jump', 'motion', 'd12', 'x');",
    )
    .unwrap();
    // Up to this migration only: a later one makes everything from an FBX again.
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..=fix]).unwrap();
    let strings = |sql: &str| -> Vec<String> {
        conn.prepare(sql).unwrap().query_map([], |r| r.get(0)).unwrap().flatten().collect()
    };
    // The still FBX, the GLB animation and the thumbnail keep theirs. The take's are dropped when it's made again,
    // which its file's contents, no longer the ones it was made from, will have happen. (Motion thumbnails are drawn
    // again by a later migration, in their rooms.)
    assert_eq!(
        strings("SELECT asset_id || ' ' || kind FROM derivatives ORDER BY asset_id, kind"),
        [
            "crate as:view:0:glb",
            "hero as:thumb.avif:abc",
            "jump as:view:0:glb",
            "jump motion",
            "run as:view:0:glb",
            "run motion"
        ]
    );
    assert_eq!(
        strings(
            "SELECT json_extract(meta, '$.take_of') || ' ' || json_extract(meta, '$.take_from') FROM assets
                  WHERE id = 'run'"
        ),
        ["hero "]
    );
}

#[test]
fn what_was_made_from_fbx_and_from_models_with_their_files_beside_them_is_made_again() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    let fix = MIGRATIONS.iter().position(|m| m.contains("WHERE ext = 'fbx' AND thumb_source IS NULL")).unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..fix]).unwrap();
    // An FBX character with a take and a clip drawn on it, an FBX with a thumbnail from the pack, a GLB with its
    // images beside it, a GLB with none, and a glTF (always converted with its files).
    conn.execute_batch(
        "PRAGMA foreign_keys = OFF;
         INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, meta, created_at, updated_at) VALUES
           ('bat', 'p1', 'h1', 'Bat.fbx', 'Bat', 'fbx', 'model', '{}', 'x', 'x'),
           ('fly', 'p1', 'h2', 'Bat@Fly.glb', 'Fly', 'glb', 'animation',
              '{\"take_of\":\"bat\",\"take\":\"Fly\",\"take_from\":\"h1\"}', 'x', 'x'),
           ('kick', 'p1', 'h3', 'kick.glb', 'kick', 'glb', 'animation', '{}', 'x', 'x'),
           ('box', 'p1', 'h4', 'box.fbx', 'box', 'fbx', 'model', '{}', 'x', 'x'),
           ('chest', 'p1', 'h5', 'chest.glb', 'chest', 'glb', 'model', '{}', 'x', 'x'),
           ('tex', 'p1', 'h6', 'chest_diff.png', 'chest_diff', 'png', 'texture', '{}', 'x', 'x'),
           ('ball', 'p1', 'h7', 'ball.glb', 'ball', 'glb', 'model', '{}', 'x', 'x'),
           ('tree', 'p1', 'h8', 'tree.gltf', 'tree', 'gltf', 'model', '{}', 'x', 'x');
         UPDATE assets SET thumb_drawn = 3;
         UPDATE assets SET thumb_source = 'pack' WHERE id = 'box';
         INSERT INTO drawn_on (asset_id, body_id) VALUES ('kick', 'bat');
         INSERT INTO asset_links (from_id, to_id, rel) VALUES ('chest', 'tex', 'texture'), ('tree', 'tex', 'texture');
         INSERT INTO derivatives (asset_id, kind, blob_hash, created_at) VALUES
           ('bat', 'as:view:0:glb', 'd1', 'x'), ('bat', 'as:thumb.avif:abc', 'd2', 'x'),
           ('fly', 'motion', 'd3', 'x'), ('kick', 'motion', 'd4', 'x'), ('kick', 'still', 'd5', 'x'),
           ('box', 'as:view:0:glb', 'd6', 'x'), ('chest', 'as:view:0:glb', 'd7', 'x'),
           ('ball', 'as:view:0:glb', 'd8', 'x'), ('tree', 'as:view:0:glb', 'd9', 'x');",
    )
    .unwrap();
    migrate(&mut conn, &dir.path().join("backups"), MIGRATIONS).unwrap();
    let strings = |sql: &str| -> Vec<String> {
        conn.prepare(sql).unwrap().query_map([], |r| r.get(0)).unwrap().flatten().collect()
    };
    // The FBXes' copies, the motion thumbnails of a clip drawn on one and the linked GLB's copy go; the thumbnail
    // image, the take's motion (its take is cut again, and drawn then), the plain GLB's and the glTF's stay.
    assert_eq!(
        strings("SELECT asset_id || ' ' || kind FROM derivatives ORDER BY asset_id, kind"),
        ["ball as:view:0:glb", "bat as:thumb.avif:abc", "fly motion", "tree as:view:0:glb"]
    );
    // FBX thumbnails are drawn again, but not one the pack gave.
    assert_eq!(
        strings("SELECT id || ' ' || thumb_drawn FROM assets WHERE ext = 'fbx' ORDER BY id"),
        ["bat 0", "box 3"]
    );
    assert_eq!(strings("SELECT json_extract(meta, '$.take_from') FROM assets WHERE id = 'fly'"), [""]);
}

#[test]
fn packs_with_unreal_packages_are_read_again_for_their_thumbnails() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    let fix = MIGRATIONS.iter().position(|m| m.contains("lower(a.ext) IN ('uasset', 'umap')")).unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..fix]).unwrap();
    // A pack of packages, one with only a level, one of plain images, one already being read and one archived.
    conn.execute_batch(
        "PRAGMA foreign_keys = OFF;
         INSERT INTO packs (id, name, status, created_at) VALUES
           ('jars', 'Jars', 'ready', 'x'), ('level', 'Level', 'ready', 'x'), ('pics', 'Pictures', 'ready', 'x'),
           ('busy', 'Busy', 'ready', 'x'), ('old', 'Old', 'ready', 'x');
         UPDATE packs SET archived_at = 'x' WHERE id = 'old';
         INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, meta, created_at, updated_at) VALUES
           ('a', 'jars', 'h1', 'Props/SM_Jar.uasset', 'SM_Jar', 'uasset', 'model', '{}', 'x', 'x'),
           ('b', 'level', 'h2', 'Maps/Demo.umap', 'Demo', 'umap', 'scene', '{}', 'x', 'x'),
           ('c', 'pics', 'h3', 'jar.png', 'jar', 'png', 'texture', '{}', 'x', 'x'),
           ('d', 'busy', 'h4', 'T_Frame.uasset', 'T_Frame', 'uasset', 'texture', '{}', 'x', 'x'),
           ('e', 'old', 'h5', 'T_Old.UASSET', 'T_Old', 'UASSET', 'texture', '{}', 'x', 'x');
         DELETE FROM jobs;
         INSERT INTO jobs (kind, pack_id, status, run_after, created_at, updated_at)
           VALUES ('materials', 'busy', 'running', 'x', 'x', 'x');",
    )
    .unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..=fix]).unwrap();
    let strings = |sql: &str| -> Vec<String> {
        conn.prepare(sql).unwrap().query_map([], |r| r.get(0)).unwrap().flatten().collect()
    };
    assert_eq!(
        strings("SELECT kind || ' ' || pack_id FROM jobs ORDER BY pack_id, kind"),
        ["materials busy", "retag jars", "retag level"]
    );
    assert_eq!(
        strings("SELECT id || ' ' || status FROM packs WHERE id <> 'p1' ORDER BY id"),
        ["busy ready", "jars ingesting", "level ingesting", "old ready", "pics ready"]
    );
}

#[test]
fn converted_assets_keep_their_originals_hash_and_old_unreal_textures_are_listed_to_recolour() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    let fix = MIGRATIONS.iter().position(|m| m.contains("ADD COLUMN orig_hash")).unwrap();
    assert!(MIGRATIONS[fix + 1].contains("CREATE TABLE unreal_recolour"));
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..fix]).unwrap();
    // A texture whose package was kept, one whose package was discarded, a sound, an editor export and a rule's.
    conn.execute_batch(
        "PRAGMA foreign_keys = OFF;
         INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, meta, created_at, updated_at) VALUES
           ('kept', 'p1', 'k', 'T_A.png', 'T_A', 'png', 'texture', '{}', 'x', 'x'),
           ('gone', 'p1', 'g', 'T_B.png', 'T_B', 'png', 'texture', '{}', 'x', 'x'),
           ('snd', 'p1', 's', 'S_C.wav', 'S_C', 'wav', 'audio', '{}', 'x', 'x'),
           ('mesh', 'p1', 'm', 'SM_D.fbx', 'SM_D', 'fbx', 'model', '{}', 'x', 'x'),
           ('tex', 'p1', 't', 'T_E.png', 'T_E', 'png', 'texture', '{}', 'x', 'x');
         INSERT INTO asset_origin (asset_id, path, ext, blob_hash, class, method, converted_at) VALUES
           ('kept', 'T_A.uasset', 'uasset', 'pkg-a', 'Texture2D', 'native', 'x'),
           ('gone', 'T_B.uasset', 'uasset', NULL, 'Texture2D', 'native', 'x'),
           ('snd', 'S_C.uasset', 'uasset', NULL, 'SoundWave', 'native', 'x'),
           ('mesh', 'SM_D.uasset', 'uasset', 'pkg-d', 'StaticMesh', 'editor', 'x'),
           ('tex', 'T_E.tga', 'tga', 'tga-e', NULL, 'rule', 'x');",
    )
    .unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..=fix + 1]).unwrap();
    let strings = |sql: &str| -> Vec<String> {
        conn.prepare(sql).unwrap().query_map([], |r| r.get(0)).unwrap().flatten().collect()
    };
    assert_eq!(
        strings(
            "SELECT asset_id || ' ' || COALESCE(orig_hash, '-') || ' ' || COALESCE(converter, '-')
                   FROM asset_origin ORDER BY asset_id"
        ),
        ["gone - -", "kept pkg-a -", "mesh pkg-d -", "snd - -", "tex tga-e -"]
    );
    assert_eq!(
        strings("SELECT asset_id || ' ' || blob_hash FROM unreal_recolour ORDER BY asset_id"),
        ["gone g", "kept k"]
    );
}

/// Deleting a row looks up the rows pointing at it in every table with a foreign key to its table: without an index
/// on the pointing column, each one reads that whole table, so deleting a big pack took minutes, not seconds.
#[test]
fn every_foreign_key_has_an_index() {
    let dir = tempfile::tempdir().unwrap();
    let pool = open(&dir.path().join("hoard.db"), &dir.path().join("backups")).unwrap();
    let conn = pool.get().unwrap();
    let strings = |sql: &str| -> Vec<String> {
        conn.prepare(sql).unwrap().query_map([], |r| r.get(0)).unwrap().map(Result::unwrap).collect()
    };
    let tables = strings(
        "SELECT name FROM sqlite_schema WHERE type = 'table' AND name NOT LIKE 'sqlite_%' AND sql NOT LIKE '%VIRTUAL%'",
    );
    let mut missing = Vec::new();
    for table in tables {
        // The first column of each foreign key, and the first column of each index (the primary key's too).
        let keys = strings(&format!(
            "SELECT DISTINCT \"from\" || ' -> ' || \"table\" FROM pragma_foreign_key_list('{table}') WHERE seq = 0"
        ));
        let led: Vec<String> = strings(&format!(
            "SELECT ii.name FROM pragma_index_list('{table}') il, pragma_index_info(il.name) ii WHERE ii.seqno = 0 AND ii.name IS NOT NULL
             UNION SELECT name FROM pragma_table_info('{table}') WHERE pk = 1"
        ));
        for key in keys {
            let column = key.split(" -> ").next().unwrap_or_default().to_owned();
            if !led.contains(&column) {
                missing.push(format!("{table}.{key}"));
            }
        }
    }
    assert!(missing.is_empty(), "foreign keys without an index: {missing:#?}");
}

/// The search index is made again with each asset's pack's words: every row keeps its number and what it had, and
/// renaming a pack, or its first Unreal package coming, changes its assets' rows.
#[test]
fn search_rows_get_their_packs_words() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    let step = MIGRATIONS.iter().position(|m| m.contains("assets_fts_next")).unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..step]).unwrap();
    conn.execute_batch(
        r#"INSERT INTO blobs (hash, size, created_at) VALUES ('h', 1, 'x');
         UPDATE packs SET name = 'Sci-Fi Kit', tags = '["style:hard-surface"]' WHERE id = 'p1';
         INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, created_at, updated_at) VALUES
           ('bot', 'p1', 'h', 'bot.fbx', 'robot', 'fbx', 'model', 'x', 'x');"#,
    )
    .unwrap();
    conn.execute_batch(
        "INSERT INTO assets_fts (asset_id, name, words, category, description, tags) VALUES ('bot', 'robot', '', '', '', '');
         UPDATE assets SET fts_row = last_insert_rowid() WHERE id = 'bot';",
    )
    .unwrap();
    let row: i64 = conn.query_row("SELECT fts_row FROM assets WHERE id = 'bot'", [], |r| r.get(0)).unwrap();
    migrate(&mut conn, &dir.path().join("backups"), MIGRATIONS).unwrap();
    let words = |c: &Connection| -> (i64, String, String, String) {
        c.query_row("SELECT rowid, name, pack_name, pack_tags FROM assets_fts", [], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
        })
        .unwrap()
    };
    let w = |n: &str, p: &str, t: &str| (row, n.to_owned(), p.to_owned(), t.to_owned());
    assert_eq!(words(&conn), w("robot", "Sci-Fi Kit", "style hard surface"));
    conn.execute("UPDATE packs SET name = 'Mech Kit' WHERE id = 'p1'", []).unwrap();
    assert_eq!(words(&conn), w("robot", "Mech Kit", "style hard surface"));
    conn.execute(
        "INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, created_at, updated_at)
         VALUES ('ue', 'p1', 'h', 'bot.uasset', 'robot', 'uasset', 'texture', 'x', 'x')",
        [],
    )
    .unwrap();
    assert_eq!(words(&conn), w("robot", "Mech Kit", "style hard surface unreal"));
    conn.execute("DELETE FROM assets WHERE id = 'ue'", []).unwrap();
    assert_eq!(words(&conn), w("robot", "Mech Kit", "style hard surface"));
}

/// Collada and the other formats Hoard reads itself now are analyzed again in the background, apart from those
/// Blender converted before, which keep their GLB.
#[test]
fn gltf_models_without_a_thumbnail_are_analyzed_again() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    let step = MIGRATIONS.iter().position(|m| m.contains("a.ext IN ('glb', 'gltf') AND a.thumb_hash IS NULL")).unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..step]).unwrap();
    conn.execute_batch(
        "INSERT INTO blobs (hash, size, created_at) VALUES ('h', 1, 'x');
         INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, created_at, updated_at) VALUES
           ('rover', 'p1', 'h', 'rover.glb', 'rover', 'glb', 'model', 'x', 'x'),
           ('helmet', 'p1', 'h', 'helmet.gltf', 'helmet', 'gltf', 'model', 'x', 'x'),
           ('drawn', 'p1', 'h', 'drawn.glb', 'drawn', 'glb', 'model', 'x', 'x'),
           ('crate', 'p1', 'h', 'crate.fbx', 'crate', 'fbx', 'model', 'x', 'x'),
           ('walk', 'p1', 'h', 'walk.glb', 'walk', 'glb', 'animation', 'x', 'x');
         UPDATE assets SET thumb_hash = 'h' WHERE id = 'drawn';",
    )
    .unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..=step]).unwrap();
    let payload: String =
        conn.query_row("SELECT payload FROM jobs WHERE kind = 'retag' AND pack_id = 'p1'", [], |r| r.get(0)).unwrap();
    let payload: serde_json::Value = serde_json::from_str(&payload).unwrap();
    let mut assets: Vec<&str> = payload["assets"].as_array().unwrap().iter().filter_map(|a| a.as_str()).collect();
    assets.sort_unstable();
    assert_eq!(assets, ["helmet", "rover"]);
}

/// Models and animations with no size yet are measured in the background, one job a pack, unless their pack isn't
/// ready or is archived, they're archived, Hoard doesn't read their format, they're takes, or they have one.
#[test]
fn models_without_a_size_are_measured() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    let step = MIGRATIONS.iter().position(|m| m.contains("'measure_models'")).unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..step]).unwrap();
    conn.execute_batch(
        "INSERT INTO blobs (hash, size, created_at) VALUES ('h', 1, 'x');
         INSERT INTO packs (id, name, status, created_at) VALUES
           ('kit', 'Kit', 'ready', 'x'), ('busy', 'Busy', 'ingesting', 'x'), ('old', 'Old', 'ready', 'x');
         UPDATE packs SET archived_at = 'x' WHERE id = 'old';
         INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, meta, created_at, updated_at) VALUES
           ('rover', 'p1', 'h', 'rover.glb', 'rover', 'glb', 'model', '{}', 'x', 'x'),
           ('crate', 'p1', 'h', 'crate.fbx', 'crate', 'fbx', 'model', '{\"triangles\":12}', 'x', 'x'),
           ('walk', 'p1', 'h', 'walk.fbx', 'walk', 'fbx', 'animation', '{}', 'x', 'x'),
           ('sized', 'p1', 'h', 'sized.obj', 'sized', 'obj', 'model', '{\"dimensions\":[1,2,3]}', 'x', 'x'),
           ('take', 'p1', 'h', 'walk@Run.glb', 'run', 'glb', 'animation', '{\"take_of\":\"walk\"}', 'x', 'x'),
           ('room', 'p1', 'h', 'room.blend', 'room', 'blend', 'model', '{}', 'x', 'x'),
           ('mocap', 'p1', 'h', 'mocap.bvh', 'mocap', 'bvh', 'animation', '{}', 'x', 'x'),
           ('wood', 'p1', 'h', 'wood.png', 'wood', 'png', 'texture', '{}', 'x', 'x'),
           ('gone', 'p1', 'h', 'gone.stl', 'gone', 'stl', 'model', '{}', 'x', 'x'),
           ('ship', 'kit', 'h', 'ship.dae', 'ship', 'dae', 'model', '{}', 'x', 'x'),
           ('half', 'busy', 'h', 'half.glb', 'half', 'glb', 'model', '{}', 'x', 'x'),
           ('dusty', 'old', 'h', 'dusty.glb', 'dusty', 'glb', 'model', '{}', 'x', 'x');
         UPDATE assets SET archived_at = 'x' WHERE id = 'gone';",
    )
    .unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..=step]).unwrap();
    let jobs: Vec<(String, Vec<String>)> = conn
        .prepare("SELECT pack_id, payload FROM jobs WHERE kind = 'measure_models' ORDER BY pack_id")
        .unwrap()
        .query_map([], |r| Ok((r.get::<_, String>(0)?, r.get::<_, String>(1)?)))
        .unwrap()
        .map(|row| {
            let (pack, payload) = row.unwrap();
            let payload: serde_json::Value = serde_json::from_str(&payload).unwrap();
            let mut ids: Vec<String> = serde_json::from_value(payload["assets"].clone()).unwrap();
            ids.sort_unstable();
            (pack, ids)
        })
        .collect();
    let want = |pack: &str, ids: &[&str]| (pack.to_owned(), ids.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>());
    assert_eq!(jobs, [want("kit", &["ship"]), want("p1", &["crate", "rover", "walk"])]);
    assert_eq!(crate::jobs::MEASURE, "measure_models", "the migration queues the job by this name, so it can't change");
}

/// Songs are looked for in the packs there already, in the background: those ready, with two sounds or more.
#[test]
fn packs_with_sounds_are_gone_through_for_songs() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    let step = MIGRATIONS.iter().position(|m| m.contains("CREATE TABLE song_parts")).unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..step]).unwrap();
    conn.execute_batch(
        "INSERT INTO blobs (hash, size, created_at) VALUES ('h', 1, 'x');
         INSERT INTO packs (id, name, status, created_at) VALUES
           ('music', 'Music', 'ready', 'x'), ('one', 'One', 'ready', 'x'), ('busy', 'Busy', 'ingesting', 'x'),
           ('old', 'Old', 'ready', 'x');
         UPDATE packs SET archived_at = 'x' WHERE id = 'old';
         INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, meta, created_at, updated_at)
           SELECT p.id || n.value, p.id, 'h', n.value || '.wav', n.value, 'wav',
                  CASE WHEN p.id = 'one' AND n.value = 'b' THEN 'texture' ELSE 'audio' END, '{}', 'x', 'x'
             FROM packs p, json_each('[\"a\",\"b\"]') n WHERE p.id IN ('music', 'one', 'busy', 'old');",
    )
    .unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..=step]).unwrap();
    let packs: Vec<String> = conn
        .prepare("SELECT pack_id FROM jobs WHERE kind = 'songs' ORDER BY pack_id")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(packs, ["music"]);
    assert_eq!(crate::jobs::SONGS, "songs", "the migration queues the job by this name, so it can't change");
}

/// Sounds whose text was read past its end lose it and are read again, and their packs' songs after them.
#[test]
fn sounds_with_garbled_text_are_read_again() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    let step = MIGRATIONS.iter().position(|m| m.contains("TABLE garbled")).unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..step]).unwrap();
    conn.execute_batch(
        "INSERT INTO blobs (hash, size, created_at) VALUES ('h', 1, 'x');
         INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, meta, source_description, created_at,
                             updated_at) VALUES
           ('storm', 'p1', 'h', 'storm.wav', 's', 'wav', 'audio', '{}', 'O' || char(18) || '  x', 'x', 'x'),
           ('mint', 'p1', 'h', 'mint.wav', 'm', 'wav', 'audio', json_object('artist', 'Logic ' || char(65533)), NULL, 'x', 'x'),
           ('song', 'p1', 'h', 'storm.dynamicmusic', 's', 'dynamicmusic', 'audio', '{}', 'O' || char(18), 'x', 'x'),
           ('rain', 'p1', 'h', 'rain.wav', 'r', 'wav', 'audio', '{\"artist\":\"ヒデ\"}', '雨 – café' || char(10) || '2', 'x', 'x');
         DELETE FROM jobs;",
    )
    .unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..=step]).unwrap();
    let list = |sql: &str| -> Vec<String> {
        conn.prepare(sql).unwrap().query_map([], |r| r.get(0)).unwrap().map(Result::unwrap).collect()
    };
    assert_eq!(list("SELECT id FROM assets WHERE source_description IS NOT NULL"), ["rain"]);
    assert_eq!(
        list("SELECT kind || ' ' || COALESCE(json_extract(payload, '$.assets'), '-') FROM jobs ORDER BY id"),
        [r#"retag ["mint","storm"]"#, "songs -"]
    );
}

/// WAVs whose artist may be the program they were made with are read again, and no others.
#[test]
fn wavs_with_an_artist_are_read_again() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    let step =
        MIGRATIONS.iter().position(|m| m.contains("a.ext IN ('wav', 'wave', 'bwf')\n         AND json_ex")).unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..step]).unwrap();
    conn.execute_batch(
        "INSERT INTO blobs (hash, size, created_at) VALUES ('h', 1, 'x');
         INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, meta, created_at, updated_at) VALUES
           ('storm', 'p1', 'h', 'storm.wav', 's', 'wav', 'audio', '{\"artist\":\"Logic Pro X\"}', 'x', 'x'),
           ('rain', 'p1', 'h', 'rain.wav', 'r', 'wav', 'audio', '{}', 'x', 'x'),
           ('tune', 'p1', 'h', 'tune.mp3', 't', 'mp3', 'audio', '{\"artist\":\"Mara Quill\"}', 'x', 'x');
         DELETE FROM jobs;",
    )
    .unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..=step]).unwrap();
    let jobs: Vec<String> = conn
        .prepare("SELECT kind || ' ' || COALESCE(json_extract(payload, '$.assets'), '-') FROM jobs ORDER BY id")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(jobs, [r#"retag ["storm"]"#, "songs -"]);
}

/// Packs with songs are gone through again, and so are those with a sound that may be part of one.
#[test]
fn packs_with_songs_are_gone_through_again() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    let step = MIGRATIONS.iter().position(|m| m.contains("UNION SELECT asset_id FROM song_suggestions")).unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..step]).unwrap();
    conn.execute_batch(
        "INSERT INTO blobs (hash, size, created_at) VALUES ('h', 1, 'x');
         INSERT INTO packs (id, name, status, created_at) VALUES
           ('songs', 'S', 'ready', 'x'), ('maybe', 'M', 'ready', 'x'), ('none', 'N', 'ready', 'x');
         INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, meta, created_at, updated_at)
           SELECT p.id || n.value, p.id, 'h', n.value, n.value, 'wav', 'audio', '{}', 'x', 'x'
             FROM packs p, json_each('[\"a\",\"b\"]') n WHERE p.id IN ('songs', 'maybe', 'none');
         INSERT INTO song_parts (asset_id, song_id, n) VALUES ('songsa', 'songsb', 0);
         INSERT INTO song_suggestions (asset_id, with_id, part) VALUES ('maybea', 'maybeb', '{}');
         DELETE FROM jobs;",
    )
    .unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..=step]).unwrap();
    let packs: Vec<String> = conn
        .prepare("SELECT kind || ' ' || pack_id FROM jobs ORDER BY pack_id")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(packs, ["songs maybe", "songs songs"]);
}

/// Packs with music are gone through again, whether songs were found in them or not.
#[test]
fn packs_with_music_are_gone_through_again() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    let step = MIGRATIONS.iter().position(|m| m.contains("AND a.category LIKE 'music%')\n         AND NOT")).unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..step]).unwrap();
    conn.execute_batch(
        "INSERT INTO blobs (hash, size, created_at) VALUES ('h', 1, 'x');
         INSERT INTO packs (id, name, status, created_at) VALUES
           ('music', 'M', 'ready', 'x'), ('waiting', 'W', 'ready', 'x'), ('steps', 'S', 'ready', 'x');
         INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, category, meta, created_at, updated_at)
           SELECT p.id, p.id, 'h', 'a', 'a', 'wav', 'audio', iif(p.id = 'steps', 'sfx', 'music/loop'), '{}', 'x', 'x'
             FROM packs p WHERE p.id IN ('music', 'waiting', 'steps');
         DELETE FROM jobs;
         INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
           VALUES ('songs', 'waiting', '{}', 'x', 'x', 'x');",
    )
    .unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..=step]).unwrap();
    let packs: Vec<String> = conn
        .prepare("SELECT pack_id FROM jobs WHERE kind = 'songs' ORDER BY pack_id")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .map(Result::unwrap)
        .collect();
    assert_eq!(packs, ["music", "waiting"]);
}

#[test]
fn models_hoard_reads_now_are_analyzed_again() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    let step = MIGRATIONS.iter().position(|m| m.contains("'vrma', 'splat', 'spz'")).unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..step]).unwrap();
    conn.execute_batch(
        "INSERT INTO blobs (hash, size, created_at) VALUES ('h', 1, 'x');
         INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, created_at, updated_at) VALUES
           ('ship', 'p1', 'h', 'ship.dae', 'ship', 'dae', 'model', 'x', 'x'),
           ('converted', 'p1', 'h', 'old.dae', 'old', 'dae', 'model', 'x', 'x'),
           ('avatar', 'p1', 'h', 'avatar.vrm', 'avatar', 'vrm', 'data', 'x', 'x'),
           ('rock', 'p1', 'h', 'rock.fbx', 'rock', 'fbx', 'model', 'x', 'x');
         INSERT INTO derivatives (asset_id, kind, blob_hash, created_at) VALUES ('converted', 'glb', 'h', 'x');",
    )
    .unwrap();
    migrate(&mut conn, &dir.path().join("backups"), MIGRATIONS).unwrap();
    let payload: String =
        conn.query_row("SELECT payload FROM jobs WHERE kind = 'retag' AND pack_id = 'p1'", [], |r| r.get(0)).unwrap();
    let payload: serde_json::Value = serde_json::from_str(&payload).unwrap();
    let mut assets: Vec<&str> = payload["assets"].as_array().unwrap().iter().filter_map(|a| a.as_str()).collect();
    assets.sort_unstable();
    assert_eq!(assets, ["avatar", "ship"]);
    assert_eq!(payload["then_llm"], serde_json::json!(false));
}

/// Textures converted from Unreal packages are read again, for the settings Hoard now keeps.
#[test]
fn unreal_textures_are_read_again_for_their_settings() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    let step = MIGRATIONS.iter().position(|m| m.contains("asset_origin ADD COLUMN texture")).unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..step]).unwrap();
    conn.execute_batch(
        "INSERT INTO blobs (hash, size, created_at) VALUES ('h', 1, 'x');
         INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, created_at, updated_at) VALUES
           ('leaf', 'p1', 'h', 'T_Leaf.png', 'leaf', 'png', 'texture', 'x', 'x'),
           ('wind', 'p1', 'h', 'S_Wind.wav', 'wind', 'wav', 'audio', 'x', 'x'),
           ('photo', 'p1', 'h', 'photo.png', 'photo', 'png', 'texture', 'x', 'x');
         INSERT INTO asset_origin (asset_id, path, ext, blob_hash, class, method, converted_at) VALUES
           ('leaf', 'T_Leaf.uasset', 'uasset', 'h', 'Texture2D', 'native', 'x'),
           ('wind', 'S_Wind.uasset', 'uasset', 'h', 'SoundWave', 'native', 'x');",
    )
    .unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..=step]).unwrap();
    let payload: String = conn
        .query_row(
            "SELECT json_extract(payload, '$.assets') FROM jobs WHERE kind = 'retag' AND pack_id = 'p1'",
            [],
            |r| r.get(0),
        )
        .unwrap();
    assert_eq!(payload, r#"["leaf"]"#);
}

/// Unreal materials are read again for what their inputs are fed, once a pack.
#[test]
fn unreal_materials_are_read_again_for_their_wiring() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    let step = MIGRATIONS.iter().position(|m| m.contains("asset_origin ADD COLUMN material")).unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..step]).unwrap();
    conn.execute_batch(
        "INSERT INTO packs (id, name, status, created_at) VALUES ('p2', 'Queued', 'ready', 'x');
         INSERT INTO blobs (hash, size, created_at) VALUES ('h', 1, 'x');
         INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, created_at, updated_at) VALUES
           ('leaf', 'p1', 'h', 'M_Leaf.json', 'leaf', 'json', 'material', 'x', 'x'),
           ('tex', 'p1', 'h', 'T_Leaf.png', 'tex', 'png', 'texture', 'x', 'x'),
           ('rock', 'p2', 'h', 'M_Rock.json', 'rock', 'json', 'material', 'x', 'x');
         INSERT INTO asset_origin (asset_id, path, ext, blob_hash, class, method, converted_at) VALUES
           ('leaf', 'M_Leaf.uasset', 'uasset', 'h', 'Material', 'native', 'x'),
           ('tex', 'T_Leaf.uasset', 'uasset', 'h', 'Texture2D', 'native', 'x'),
           ('rock', 'M_Rock.uasset', 'uasset', 'h', 'Material', 'native', 'x');
         DELETE FROM jobs;
         INSERT INTO jobs (kind, pack_id, run_after, created_at, updated_at) VALUES ('retag', 'p2', 'x', 'x', 'x');",
    )
    .unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..=step]).unwrap();
    let jobs: Vec<String> = conn
        .prepare("SELECT pack_id || ' ' || COALESCE(json_extract(payload, '$.assets'), '-') FROM jobs ORDER BY pack_id")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    assert_eq!(jobs, [r#"p1 ["leaf"]"#, "p2 -"]);
}

/// Unreal materials that couldn't be followed are read again; those that could keep what was read.
#[test]
fn layered_unreal_materials_are_read_again() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    let step = MIGRATIONS.iter().position(|m| m.contains("material IN ('false', '{}')")).unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..step]).unwrap();
    conn.execute_batch(
        r#"INSERT INTO packs (id, name, status, created_at) VALUES ('p2', 'Plain', 'ready', 'x');
         INSERT INTO blobs (hash, size, created_at) VALUES ('h', 1, 'x');
         INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, created_at, updated_at)
           SELECT value, iif(value = 'plain', 'p2', 'p1'), 'h', value, value, 'json', 'material', 'x', 'x'
             FROM json_each('["body", "part", "gone", "plain"]');
         INSERT INTO asset_origin (asset_id, path, ext, blob_hash, class, method, converted_at, material) VALUES
           ('body', 'a', 'uasset', 'h', 'Material', 'native', 'x', 'false'),
           ('part', 'b', 'uasset', 'h', 'Material', 'native', 'x', '{"BaseColor":"other"}'),
           ('gone', 'c', 'uasset', NULL, 'Material', 'native', 'x', '{"BaseColor":"other"}'),
           ('plain', 'd', 'uasset', 'h', 'Material', 'native', 'x', '{"Metallic":{"value":[1,1,1,1]}}');
         DELETE FROM jobs;"#,
    )
    .unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..=step]).unwrap();
    let all = |sql: &str| -> String { conn.query_row(sql, [], |r| r.get(0)).unwrap() };
    assert_eq!(
        all("SELECT group_concat(asset_id ORDER BY asset_id) FROM asset_origin WHERE material IS NULL"),
        "body,part"
    );
    assert_eq!(all("SELECT group_concat(kind || ' ' || pack_id) FROM jobs"), "materials p1");
}

/// Those with everything switched off are too, though they were read since.
#[test]
fn switched_unreal_materials_are_read_again() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    let step = MIGRATIONS.iter().position(|m| m.contains("blob_hash IS NOT NULL AND material LIKE")).unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..step]).unwrap();
    conn.execute_batch(
        r#"INSERT INTO blobs (hash, size, created_at) VALUES ('h', 1, 'x');
         INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, created_at, updated_at)
           SELECT value, 'p1', 'h', value, value, 'json', 'material', 'x', 'x' FROM json_each('["all", "gone", "plain"]');
         INSERT INTO asset_origin (asset_id, path, ext, blob_hash, class, method, converted_at, material) VALUES
           ('all', 'a', 'uasset', 'h', 'Material', 'native', 'x', '{"BaseColor":{"lerp":["other","other","other"]}}'),
           ('gone', 'b', 'uasset', NULL, 'Material', 'native', 'x', '{"BaseColor":"other"}'),
           ('plain', 'c', 'uasset', 'h', 'Material', 'native', 'x', '{"Metallic":{"value":[1,1,1,1]}}');
         DELETE FROM jobs;"#,
    )
    .unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..=step]).unwrap();
    let all = |sql: &str| -> String { conn.query_row(sql, [], |r| r.get(0)).unwrap() };
    assert_eq!(all("SELECT group_concat(asset_id) FROM asset_origin WHERE material IS NULL"), "all");
    assert_eq!(all("SELECT group_concat(kind || ' ' || pack_id) FROM jobs"), "materials p1");
}

/// Animations Unreal Editor had no mesh for are tried again; nothing else that failed is.
#[test]
fn failed_animations_are_tried_again() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    let step = MIGRATIONS.iter().position(|m| m.contains("tried again, with a mesh")).unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..step]).unwrap();
    conn.execute_batch(
        r#"INSERT INTO blobs (hash, size, created_at) VALUES ('h', 1, 'x');
         INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, created_at, updated_at)
           SELECT value, 'p1', 'h', value, value, 'uasset', 'other', 'x', 'x' FROM json_each('["walk", "mesh", "blend"]');
         INSERT INTO unreal_status (asset_id, status, class, reason, updated_at) VALUES
           ('walk', 'failed', 'AnimSequence', 'x', 'x'),
           ('mesh', 'failed', 'SkeletalMesh', 'x', 'x'),
           ('blend', 'unsupported', 'BlendSpace', 'x', 'x');"#,
    )
    .unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..=step]).unwrap();
    let waiting: String = conn
        .query_row("SELECT group_concat(asset_id) FROM unreal_status WHERE status = 'needs_editor'", [], |r| r.get(0))
        .unwrap();
    assert_eq!(waiting, "walk");
}

/// Every take made before takes copied out only their own clip's bytes is made again, whatever its file's format;
/// nothing else is touched.
#[test]
fn takes_carrying_their_whole_file_are_made_again() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    let step = MIGRATIONS
        .iter()
        .position(|m| m.contains("'$.take_from', '') WHERE json_extract(meta, '$.take_of') IS NOT NULL"))
        .unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..step]).unwrap();
    conn.execute_batch(
        r#"INSERT INTO blobs (hash, size, created_at) VALUES ('h1', 1, 'x'), ('h2', 1, 'x'), ('h3', 1, 'x');
         INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, meta, created_at, updated_at) VALUES
           ('hero', 'p1', 'h1', 'hero.glb', 'hero', 'glb', 'model', '{}', 'x', 'x'),
           ('run', 'p1', 'h2', 'hero@Run.glb', 'Run', 'glb', 'animation',
              '{"take_of":"hero","take":"Run","take_from":"h1"}', 'x', 'x'),
           ('jump', 'p1', 'h3', 'jump.glb', 'jump', 'glb', 'animation', '{"secs":1}', 'x', 'x');"#,
    )
    .unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..=step]).unwrap();
    let meta =
        |id: &str| -> String { conn.query_row("SELECT meta FROM assets WHERE id = ?1", [id], |r| r.get(0)).unwrap() };
    assert_eq!(meta("run"), r#"{"take_of":"hero","take":"Run","take_from":""}"#);
    assert_eq!(meta("hero"), "{}");
    assert_eq!(meta("jump"), r#"{"secs":1}"#);
}

/// Packs with models exported from Unreal look for their materials again, unless about to.
#[test]
fn unreal_models_look_for_their_materials() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    let step = MIGRATIONS.iter().position(|m| m.contains("('StaticMesh', 'SkeletalMesh')")).unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..step]).unwrap();
    conn.execute_batch(
        "INSERT INTO packs (id, name, status, created_at) VALUES ('p2', 'Queued', 'ready', 'x'), ('p3', 'Other', 'ready', 'x');
         INSERT INTO blobs (hash, size, created_at) VALUES ('h', 1, 'x');
         INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, created_at, updated_at) VALUES
           ('rock', 'p1', 'h', 'SM_Rock.fbx', 'rock', 'fbx', 'model', 'x', 'x'),
           ('man', 'p2', 'h', 'SK_Man.fbx', 'man', 'fbx', 'model', 'x', 'x'),
           ('tree', 'p3', 'h', 'Tree.fbx', 'tree', 'fbx', 'model', 'x', 'x');
         INSERT INTO asset_origin (asset_id, path, ext, blob_hash, class, method, converted_at) VALUES
           ('rock', 'SM_Rock.uasset', 'uasset', 'h', 'StaticMesh', 'editor', 'x'),
           ('man', 'SK_Man.uasset', 'uasset', 'h', 'SkeletalMesh', 'editor', 'x');
         DELETE FROM jobs;
         INSERT INTO jobs (kind, pack_id, run_after, created_at, updated_at) VALUES ('retag', 'p2', 'x', 'x', 'x');",
    )
    .unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..=step]).unwrap();
    let jobs: Vec<String> = conn
        .prepare("SELECT kind || ' ' || pack_id FROM jobs ORDER BY pack_id")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    assert_eq!(jobs, ["materials p1", "retag p2"]);
}

/// Unreal animations that failed as they loaded are tried again, but not one with no skeleton, nor another kind of asset.
#[test]
fn animations_that_failed_to_load_are_tried_again() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    let step = MIGRATIONS.iter().position(|m| m.contains("errors as it loads passed over")).unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..step]).unwrap();
    conn.execute_batch(
        r#"INSERT INTO blobs (hash, size, created_at) VALUES ('h', 1, 'x');
         INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, meta, created_at, updated_at) VALUES
           ('idle', 'p1', 'h', 'idle', 'idle', 'uasset', 'animation', '{"ue_tags":{"Skeleton":"Skeleton''/Game/S.S''"}}', 'x', 'x'),
           ('lost', 'p1', 'h', 'lost', 'lost', 'uasset', 'animation', '{"ue_tags":{"Skeleton":"None"}}', 'x', 'x'),
           ('bare', 'p1', 'h', 'bare', 'bare', 'uasset', 'animation', '{}', 'x', 'x'),
           ('mesh', 'p1', 'h', 'mesh', 'mesh', 'uasset', 'model', '{"ue_tags":{"Skeleton":"Skeleton''/Game/S.S''"}}', 'x', 'x');
         INSERT INTO unreal_status (asset_id, status, class, reason, updated_at) VALUES
           ('idle', 'failed', 'AnimSequence', 'x', 'x'), ('lost', 'failed', 'AnimSequence', 'x', 'x'),
           ('bare', 'failed', 'AnimSequence', 'x', 'x'), ('mesh', 'failed', 'SkeletalMesh', 'x', 'x');"#,
    )
    .unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..=step]).unwrap();
    let waiting: String = conn
        .query_row("SELECT group_concat(asset_id) FROM unreal_status WHERE status = 'needs_editor'", [], |r| r.get(0))
        .unwrap();
    assert_eq!(waiting, "idle");
}

/// Models whose thumbnail came out all black are drawn again, in case their color is in their glow; those with any color
/// in it, in a pack's materials or drawn from a `.blend` aren't.
#[test]
fn black_models_are_drawn_again() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    let step = MIGRATIONS.iter().position(|m| m.contains("'[0-4]?0000??'")).unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..step]).unwrap();
    conn.execute_batch(
        r#"INSERT INTO blobs (hash, size, created_at) VALUES ('h', 1, 'x'), ('black', 1, 'x'), ('dark', 1, 'x'), ('red', 1, 'x');
         INSERT INTO looks (thumb_hash, version, palette, descriptor, phash) VALUES
           ('black', 1, x'000000ff', x'00', 0), ('dark', 1, x'2f0000cc42000033', x'00', 0),
           ('red', 1, x'2f0000cc42300033', x'00', 0);
         INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, meta, thumb_hash, created_at, updated_at) VALUES
           ('bunny', 'p1', 'h', 'bunny.usdz', 'bunny', 'usdz', 'model', '{}', 'black', 'x', 'x'),
           ('grass', 'p1', 'h', 'grass.fbx', 'grass', 'fbx', 'model', '{}', 'dark', 'x', 'x'),
           ('shoe', 'p1', 'h', 'shoe.glb', 'shoe', 'glb', 'model', '{}', 'red', 'x', 'x'),
           ('tire', 'p1', 'h', 'tire.fbx', 'tire', 'fbx', 'model', '{"thumb_dressed":"m"}', 'black', 'x', 'x'),
           ('scene', 'p1', 'h', 'scene.blend', 'scene', 'blend', 'model', '{}', 'black', 'x', 'x'),
           ('night', 'p1', 'h', 'night.png', 'night', 'png', 'texture', '{}', 'black', 'x', 'x');
         UPDATE assets SET thumb_drawn = 2;"#,
    )
    .unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..=step]).unwrap();
    let again: Vec<String> = conn
        .prepare("SELECT id FROM assets WHERE thumb_drawn = 0 AND thumb_hash IS NOT NULL ORDER BY id")
        .unwrap()
        .query_map([], |r| r.get(0))
        .unwrap()
        .collect::<rusqlite::Result<_>>()
        .unwrap();
    assert_eq!(again, ["bunny", "grass"]);
}

/// GPU textures and cursors are read again, and what was made from them goes; other pictures are left be.
#[test]
fn gpu_textures_are_read_again() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    let step = MIGRATIONS.iter().position(|m| m.contains("'vtf', 'cur'")).unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..step]).unwrap();
    conn.execute_batch(
        "PRAGMA foreign_keys = OFF;
         DELETE FROM jobs;
         UPDATE packs SET status = 'ready' WHERE id = 'p1';
         INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, meta, created_at, updated_at) VALUES
           ('leaf', 'p1', 'h1', 'leaf.dds', 'leaf', 'dds', 'texture', '{}', 'x', 'x'),
           ('sky', 'p1', 'h2', 'sky.ktx2', 'sky', 'ktx2', 'texture', '{\"analysis_error\":\"no\"}', 'x', 'x'),
           ('wall', 'p1', 'h3', 'wall.png', 'wall', 'png', 'texture', '{}', 'x', 'x');
         INSERT INTO derivatives (asset_id, kind, blob_hash, created_at) VALUES
           ('leaf', 'lite', 'd1', 'x'), ('leaf', 'as:png', 'd2', 'x'), ('wall', 'lite', 'd3', 'x');",
    )
    .unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..=step]).unwrap();
    let strings = |sql: &str| -> Vec<String> {
        conn.prepare(sql).unwrap().query_map([], |r| r.get(0)).unwrap().collect::<rusqlite::Result<_>>().unwrap()
    };
    assert_eq!(strings("SELECT asset_id || ' ' || kind FROM derivatives"), ["wall lite"]);
    assert_eq!(
        strings("SELECT e.value FROM jobs j, json_each(j.payload, '$.assets') e WHERE j.kind = 'retag' ORDER BY 1"),
        ["leaf", "sky"]
    );
    assert_eq!(strings("SELECT json_type(payload, '$.then_llm') FROM jobs WHERE kind = 'retag'"), ["false"]);
}

/// Models with bare materials have them read again, and their packs are gone through again: once, also where the step
/// before queued some of the pack's files (whose job goes through all its materials).
#[test]
fn bare_materials_are_read_again_for_vertex_colors() {
    let dir = tempfile::tempdir().unwrap();
    let mut conn = baseline_db(dir.path());
    let step = MIGRATIONS.iter().position(|m| m.contains("json_remove(meta, '$.bare_slots')")).unwrap();
    // From before the GPU textures' step, so both run in one upgrade.
    let gpu = MIGRATIONS.iter().position(|m| m.contains("'vtf', 'cur'")).unwrap();
    assert!(gpu < step);
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..gpu]).unwrap();
    conn.execute_batch(
        r#"PRAGMA foreign_keys = OFF;
         DELETE FROM jobs;
         INSERT INTO packs (id, name, status, created_at) VALUES
           ('bare', 'Bare', 'ready', 'x'), ('both', 'Both', 'ready', 'x'), ('none', 'None', 'ready', 'x');
         INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, meta, created_at, updated_at) VALUES
           ('crate', 'bare', 'h1', 'crate.glb', 'crate', 'glb', 'model', '{"bare_slots":["Paint"],"nodes":1}', 'x', 'x'),
           ('barrel', 'both', 'h2', 'barrel.fbx', 'barrel', 'fbx', 'model', '{"bare_slots":["Wood"]}', 'x', 'x'),
           ('leaf', 'both', 'h3', 'leaf.dds', 'leaf', 'dds', 'texture', '{}', 'x', 'x'),
           ('chair', 'none', 'h4', 'chair.glb', 'chair', 'glb', 'model', '{"bare_slots":[]}', 'x', 'x');"#,
    )
    .unwrap();
    migrate(&mut conn, &dir.path().join("backups"), &MIGRATIONS[..=step]).unwrap();
    let strings = |sql: &str| -> Vec<String> {
        conn.prepare(sql).unwrap().query_map([], |r| r.get(0)).unwrap().collect::<rusqlite::Result<_>>().unwrap()
    };
    assert_eq!(strings("SELECT pack_id || ' ' || kind FROM jobs ORDER BY 1"), ["bare materials", "both retag"]);
    assert_eq!(strings("SELECT id FROM assets WHERE json_type(meta, '$.bare_slots') IS NOT NULL"), ["chair"]);
    assert_eq!(strings("SELECT json_extract(meta, '$.nodes') || '' FROM assets WHERE id = 'crate'"), ["1"]);
}
