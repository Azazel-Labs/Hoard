//! Every change to the schema since the baseline, in order.

/// Whether another asset needs the asset being updated as its data, by a link or as a material's map: what step 82
/// keeps in `assets.supports` (see [`SUPPORTING`](crate::db::SUPPORTING)). Frozen with that step, like it.
macro_rules! needed_82 {
    () => {
        "(EXISTS (SELECT 1 FROM asset_links l WHERE l.to_id = assets.id
              AND (l.rel IN ('buffer', 'sidecar', 'sprite', 'format', 'sample')
                   OR (l.rel = 'material' AND assets.ext = 'mtl')
                   OR (l.rel = 'texture' AND assets.kind = 'texture'
                       AND EXISTS (SELECT 1 FROM assets s WHERE s.id = l.from_id AND s.kind = 'sheet'))))
           OR EXISTS (SELECT 1 FROM material_maps m WHERE m.texture_id = assets.id))"
    };
}

/// [`needed_82`] with a model's import options (`options`, see `crate::kiwicat`) among the files another needs: what
/// step 148 keeps in `assets.supports`. Frozen with that step, like it.
macro_rules! needed_148 {
    () => {
        "(EXISTS (SELECT 1 FROM asset_links l WHERE l.to_id = assets.id
              AND (l.rel IN ('buffer', 'sidecar', 'sprite', 'format', 'sample', 'options')
                   OR (l.rel = 'material' AND assets.ext = 'mtl')
                   OR (l.rel = 'texture' AND assets.kind = 'texture'
                       AND EXISTS (SELECT 1 FROM assets s WHERE s.id = l.from_id AND s.kind = 'sheet'))))
           OR EXISTS (SELECT 1 FROM material_maps m WHERE m.texture_id = assets.id))"
    };
}

/// A pack's words for the search index besides its name, as step 97 has them: its tags (`:` and `-` as spaces, as
/// an asset's are) and `unreal` where it has Unreal packages. Frozen with that step.
macro_rules! pack_tags_97 {
    ($tags:literal, $id:literal) => {
        concat!(
            "concat_ws(' ', (SELECT group_concat(replace(replace(value, ':', ' '), '-', ' '), ' ')
                              FROM json_each(CASE WHEN json_valid(",
            $tags,
            ") THEN ",
            $tags,
            " ELSE '[]' END)),
                        CASE WHEN EXISTS (SELECT 1 FROM pack_kinds k WHERE k.pack_id = ",
            $id,
            " AND k.unreal > 0)
                             THEN 'unreal' END)"
        )
    };
}
/// Put a pack's words back in the search rows of all its assets (see step 97). Frozen with that step.
macro_rules! pack_words_97 {
    ($id:literal) => {
        concat!(
            "UPDATE assets_fts SET (pack_name, pack_tags) =
                 (SELECT p.name, ",
            pack_tags_97!("p.tags", "p.id"),
            " FROM packs p WHERE p.id = ",
            $id,
            ")
               WHERE rowid IN (SELECT fts_row FROM assets WHERE pack_id = ",
            $id,
            " AND fts_row IS NOT NULL);"
        )
    };
}

/// Changes since the baseline, oldest first. Step `i` takes the database from `BASELINE_VERSION + i` to
/// `BASELINE_VERSION + i + 1`, inside one transaction, so a failing step leaves the database untouched.
///
/// **Append only.** Never edit, reorder or remove a step once it has shipped: databases out there have run it.
/// And don't change [`BASELINE`](super::baseline::BASELINE) either; a new table, column or index is a new step here. A step can be any SQL
/// SQLite accepts in a transaction, e.g. `ALTER TABLE packs ADD COLUMN notes TEXT;` or a table rebuild.
pub(in crate::db) const MIGRATIONS: &[&str] = &[
    // 9: settings changed from the portal (see `settings.rs`).
    "CREATE TABLE settings (key TEXT PRIMARY KEY, value TEXT NOT NULL) WITHOUT ROWID;",
    // 10: the AI tagger's tags are source `ai`, not `llm`.
    "UPDATE asset_tags SET source = 'ai' WHERE source = 'llm';",
    // 11: descriptions by where they come from. `description` becomes a person's alone; what was there and not
    // edited by hand moves to the AI's (if the AI tagged that asset, since it wrote the description then) or the
    // file's own.
    "ALTER TABLE assets ADD COLUMN source_description TEXT;
     ALTER TABLE assets ADD COLUMN ai_description TEXT;
     UPDATE assets SET ai_description = description, description = NULL
      WHERE human_edited = 0 AND description IS NOT NULL
        AND EXISTS (SELECT 1 FROM asset_tags t WHERE t.asset_id = assets.id AND t.source = 'ai');
     UPDATE assets SET source_description = description, description = NULL
      WHERE human_edited = 0 AND description IS NOT NULL;",
    // 12: the archive. An archived pack or asset is left out of searches until it's restored or deleted for good.
    "ALTER TABLE packs ADD COLUMN archived_at TEXT;
     ALTER TABLE assets ADD COLUMN archived_at TEXT;
     CREATE INDEX assets_archived ON assets(archived_at) WHERE archived_at IS NOT NULL;",
    // 13: library locations (see `locations.rs`). A pack found in a watched folder records which one and the
    // folder it is, since its files are read from there.
    "CREATE TABLE locations (
       id         INTEGER PRIMARY KEY,
       name       TEXT NOT NULL,
       mode       TEXT NOT NULL,
       path       TEXT NOT NULL,
       kinds      TEXT NOT NULL DEFAULT '[]',
       catch_all  INTEGER NOT NULL DEFAULT 0,
       scanned_at TEXT,
       created_at TEXT NOT NULL
     );
     ALTER TABLE packs ADD COLUMN location_id INTEGER REFERENCES locations(id);
     ALTER TABLE packs ADD COLUMN folder TEXT;
     CREATE INDEX packs_location ON packs(location_id) WHERE location_id IS NOT NULL;",
    // 14: watched folders. What was deleted for good from one stays deleted when it's rescanned (the files are
    // still there: Hoard never deletes them), and a pack whose folder went missing waits a while before it's
    // dropped, in case the folder is only offline.
    "CREATE TABLE skipped_files (
       pack_id TEXT NOT NULL REFERENCES packs(id) ON DELETE CASCADE,
       path    TEXT NOT NULL,
       PRIMARY KEY (pack_id, path)
     ) WITHOUT ROWID;
     CREATE TABLE skipped_folders (
       location_id INTEGER NOT NULL REFERENCES locations(id) ON DELETE CASCADE,
       folder      TEXT NOT NULL,
       PRIMARY KEY (location_id, folder)
     ) WITHOUT ROWID;
     ALTER TABLE packs ADD COLUMN missing_since TEXT;",
    // 15: Settings → Maintenance keeps a history of its runs (see `maintenance.rs`).
    "CREATE TABLE maintenance_runs (
       id          INTEGER PRIMARY KEY AUTOINCREMENT,
       task        TEXT NOT NULL,
       started_at  TEXT NOT NULL,
       finished_at TEXT,
       ok          INTEGER,
       summary     TEXT
     );",
    // 16: accounts, replacing the shared HOARD_TOKEN (see the `auth` module). Sessions and access tokens are stored as
    // SHA-256 hashes, so a copy of the database doesn't let anyone in.
    "CREATE TABLE users (
       id            INTEGER PRIMARY KEY AUTOINCREMENT,
       username      TEXT NOT NULL UNIQUE COLLATE NOCASE,
       password_hash TEXT NOT NULL,
       created_at    TEXT NOT NULL
     );
     CREATE TABLE sessions (
       token_hash   TEXT PRIMARY KEY,
       user_id      INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
       created_at   TEXT NOT NULL,
       last_seen_at TEXT NOT NULL
     ) WITHOUT ROWID;
     CREATE TABLE access_tokens (
       id           INTEGER PRIMARY KEY AUTOINCREMENT,
       name         TEXT NOT NULL,
       token_hash   TEXT NOT NULL UNIQUE,
       created_by   INTEGER REFERENCES users(id) ON DELETE SET NULL,
       created_at   TEXT NOT NULL,
       last_used_at TEXT
     );",
    // 17: when a cached "download as" conversion was last handed out, so the cache can drop the least recently used
    // when it outgrows its limit (see `formats::trim_conversions`).
    "ALTER TABLE derivatives ADD COLUMN used_at TEXT;",
    // 18: apps (Claude and other MCP clients) that sign in over OAuth, and what each person let them do (see
    // `oauth.rs`). Tokens are stored as hashes.
    "CREATE TABLE oauth_clients (
       id            TEXT PRIMARY KEY,
       name          TEXT NOT NULL,
       redirect_uris TEXT NOT NULL,
       secret_hash   TEXT,
       created_at    TEXT NOT NULL
     ) WITHOUT ROWID;
     CREATE TABLE oauth_grants (
       id                INTEGER PRIMARY KEY AUTOINCREMENT,
       client_id         TEXT NOT NULL REFERENCES oauth_clients(id) ON DELETE CASCADE,
       user_id           INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
       access_hash       TEXT NOT NULL UNIQUE,
       access_expires_at INTEGER NOT NULL,
       refresh_hash      TEXT NOT NULL UNIQUE,
       created_at        TEXT NOT NULL,
       last_used_at      TEXT
     );",
    // 19: tags merged into others. Tagging maps the old name to the new one, so a merged tag stays merged when the
    // taggers run again (see `merge_tags`).
    "CREATE TABLE tag_aliases (tag TEXT PRIMARY KEY, into_tag TEXT NOT NULL) WITHOUT ROWID;",
    // 20: search by look (see `looks`): a palette, visual descriptor and perceptual hash per thumbnail, and image
    // embeddings from an optional model. Keyed by the thumbnail's blob, so a new thumbnail is simply a new row.
    "CREATE TABLE looks (
       thumb_hash TEXT PRIMARY KEY,
       version    INTEGER NOT NULL,
       palette    BLOB NOT NULL,
       descriptor BLOB NOT NULL,
       phash      INTEGER NOT NULL
     ) WITHOUT ROWID;
     CREATE TABLE look_embeddings (
       thumb_hash TEXT NOT NULL,
       model      TEXT NOT NULL,
       vector     BLOB NOT NULL,
       PRIMARY KEY (thumb_hash, model)
     ) WITHOUT ROWID;",
    // 21: materials made from texture maps (see `materials`): which textures each one uses, and as what. Every
    // pack gets a look for them.
    "CREATE TABLE material_maps (
       material_id TEXT NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
       texture_id  TEXT NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
       role        TEXT NOT NULL,
       resolution  TEXT,
       PRIMARY KEY (material_id, texture_id)
     ) WITHOUT ROWID;
     CREATE INDEX material_maps_texture ON material_maps(texture_id);
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs WHERE status = 'ready';",
    // 22: where an asset's thumbnail came from, when not the server's analysis: `browser` or `browser-partial`
    // (see `Asset::thumb_source`). NULL is the server's own.
    "ALTER TABLE assets ADD COLUMN thumb_source TEXT;",
    // 23: what a pack's own files say (a Megascans JSON's tags, and when they were read), who sells it, and the store
    // lookup: suggestions found in the background, and whether the store page was attached automatically.
    "ALTER TABLE packs ADD COLUMN file_tags TEXT;
     ALTER TABLE packs ADD COLUMN files_read_at TEXT;
     ALTER TABLE pack_context ADD COLUMN seller TEXT;
     ALTER TABLE pack_context ADD COLUMN store_license TEXT;
     ALTER TABLE pack_context ADD COLUMN store_auto TEXT;
     ALTER TABLE pack_context ADD COLUMN store_matches TEXT;
     ALTER TABLE pack_context ADD COLUMN store_lookup_at TEXT;",
    // 24: image search: each thumbnail's CLIP embedding (512 signed bytes; empty when it isn't a readable picture).
    "CREATE TABLE embeddings (
       thumb_hash TEXT PRIMARY KEY,
       model      TEXT NOT NULL,
       vector     BLOB NOT NULL
     ) WITHOUT ROWID;",
    // 25: Settings → Issues (see `issues.rs`): problems that aren't kept anywhere else, and quick ways to the files
    // whose analysis failed.
    "CREATE TABLE issues (
       id          INTEGER PRIMARY KEY AUTOINCREMENT,
       key         TEXT NOT NULL UNIQUE,
       kind        TEXT NOT NULL,
       pack_id     TEXT REFERENCES packs(id) ON DELETE CASCADE,
       location_id INTEGER REFERENCES locations(id) ON DELETE CASCADE,
       subject     TEXT NOT NULL DEFAULT '',
       message     TEXT NOT NULL,
       count       INTEGER NOT NULL DEFAULT 1,
       first_at    TEXT NOT NULL,
       last_at     TEXT NOT NULL
     );
     CREATE INDEX issues_kind ON issues(kind, last_at);
     CREATE INDEX issues_pack ON issues(pack_id) WHERE pack_id IS NOT NULL;
     CREATE INDEX assets_analysis_error ON assets(updated_at) WHERE json_extract(meta, '$.analysis_error') IS NOT NULL;
     CREATE INDEX assets_thumb_error ON assets(updated_at) WHERE json_extract(meta, '$.thumb_error') IS NOT NULL;",
    // 26: a material only one model uses becomes part of it (`materials::mark_owned`), worked out by looking at each
    // pack's materials again. A browser drawing of a model that wears a material may have been taken before the
    // material's maps arrived (all white): it's drawn again when the model is next opened.
    "UPDATE assets SET thumb_source = 'browser-partial'
       WHERE thumb_source = 'browser' AND id IN (SELECT from_id FROM asset_links WHERE rel = 'material');
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready'
        AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id AND a.ext = 'material');",
    // 27: the server's own thumbnails of models that wear a material are drawn again with its color map on
    // (`materials::dress_models`, run with each pack's materials).
    "INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready'
        AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id AND a.ext = 'material');",
    // 28: browser drawings of models that wear a material, by name or through its maps beside them, may be all white
    // (taken before the maps arrived; 26 caught only the first kind). A browser draws them afresh the next time the
    // model is opened, and FBX and OBJ ones go back to being the server's, which draws them again with the color map.
    "UPDATE assets SET thumb_source = CASE WHEN ext IN ('fbx', 'obj') THEN NULL ELSE 'browser-partial' END
       WHERE thumb_source IN ('browser', 'browser-partial') AND kind = 'model'
         AND EXISTS (SELECT 1 FROM asset_links l WHERE l.from_id = assets.id
                       AND (l.rel = 'material' OR l.to_id IN (SELECT texture_id FROM material_maps)));
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready'
        AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id AND a.ext = 'material')
        AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind = 'materials' AND j.pack_id = p.id);",
    // 29: the server draws glTF, GLB, STL and PLY models with the color map of the material they wear too, so their
    // browser drawings that may be all white go back to being the server's (as 28 did for FBX and OBJ).
    "UPDATE assets SET thumb_source = NULL
       WHERE thumb_source IN ('browser', 'browser-partial') AND kind = 'model' AND ext IN ('glb', 'gltf', 'stl', 'ply')
         AND EXISTS (SELECT 1 FROM asset_links l WHERE l.from_id = assets.id
                       AND (l.rel = 'material' OR l.to_id IN (SELECT texture_id FROM material_maps)));
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready'
        AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id AND a.ext = 'material')
        AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind = 'materials' AND j.pack_id = p.id);",
    // 30: STL files can color their facets, which the server now draws (`materials::recolor_stls`, run with each
    // pack's materials). Browser drawings of them go back to the server, and a browser draws them afresh when opened.
    "UPDATE assets SET meta = json_set(meta, '$.recolor', 1), thumb_source = NULL
       WHERE kind = 'model' AND ext = 'stl' AND thumb_hash IS NOT NULL;
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready'
        AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id AND a.ext = 'stl' AND a.kind = 'model')
        AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind = 'materials' AND j.pack_id = p.id);",
    // 31: images say whether they were made or edited with AI (`provenance`), read on analysis; ones already read are
    // looked at with each pack's materials job.
    "UPDATE assets SET meta = json_set(meta, '$.provenance', 1) WHERE kind = 'texture';
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready'
        AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id AND a.kind = 'texture')
        AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind = 'materials' AND j.pack_id = p.id);",
    // 32: a material's maps are named after it and what they're for (`naming::name_maps`), done with each pack's
    // materials job.
    "INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready'
        AND EXISTS (SELECT 1 FROM material_maps mm JOIN assets a ON a.id = mm.material_id WHERE a.pack_id = p.id)
        AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind = 'materials' AND j.pack_id = p.id);",
    // 33: packs with USD models are analyzed again, now that Hoard reads USD, and so are packs with .blend files:
    // a .blend without a preview of its own had a picture of the Blender window as its thumbnail.
    "UPDATE packs SET status = 'ingesting'
       WHERE status = 'ready' AND archived_at IS NULL
         AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = packs.id
                     AND a.ext IN ('blend', 'usd', 'usda', 'usdc', 'usdz'))
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = packs.id AND j.status IN ('queued', 'running'));
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'retag', id, '{\"then_llm\":false}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ingesting'
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = p.id AND j.status IN ('queued', 'running'));",
    // 34: packs with a Megascans `<id>.json` are read again, for the maps, levels of detail and real size it lists.
    "UPDATE packs SET status = 'ingesting'
       WHERE status = 'ready' AND archived_at IS NULL
         AND EXISTS (SELECT 1 FROM asset_links l JOIN assets a ON a.id = l.to_id
                     WHERE l.rel = 'sidecar' AND a.pack_id = packs.id)
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = packs.id AND j.status IN ('queued', 'running'));
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'retag', id, '{\"then_llm\":false}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ingesting'
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = p.id AND j.status IN ('queued', 'running'));",
    // 35: the server draws glass (glTF's transmission) see-through. Its thumbnails of glTF and GLB models are looked
    // at again with each pack's materials job (`materials::redraw_glass`), which redraws the ones with glass. The job
    // also does what 28-32 left for it in packs whose materials job had already run once (those skipped them).
    "UPDATE assets SET meta = json_set(COALESCE(meta, '{}'), '$.reglass', 1)
       WHERE kind = 'model' AND ext IN ('glb', 'gltf') AND thumb_source IS NULL AND thumb_hash IS NOT NULL;
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready'
        AND (EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id
                     AND (json_extract(a.meta, '$.reglass') IS NOT NULL OR json_extract(a.meta, '$.recolor') IS NOT NULL
                          OR json_extract(a.meta, '$.provenance') IS NOT NULL
                          OR (a.ext = 'material' AND EXISTS (SELECT 1 FROM material_maps mm
                                                             WHERE mm.material_id = a.id)))))
        AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind = 'materials' AND j.pack_id = p.id
                          AND j.status IN ('queued', 'running'));",
    // 36: roles (see `auth::Role`). Everyone could do everything before, so existing accounts and tokens are admins.
    "ALTER TABLE users ADD COLUMN role TEXT NOT NULL DEFAULT 'admin' CHECK (role IN ('view', 'edit', 'admin'));
     ALTER TABLE access_tokens ADD COLUMN role TEXT NOT NULL DEFAULT 'admin' CHECK (role IN ('view', 'edit', 'admin'));",
    // 37: each person's favorite assets and saved searches (see `me`).
    "CREATE TABLE favourites (
       user_id  INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
       asset_id TEXT NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
       added_at TEXT NOT NULL,
       PRIMARY KEY (user_id, asset_id)
     );
     CREATE INDEX favourites_asset ON favourites(asset_id);
     CREATE TABLE saved_searches (
       id         INTEGER PRIMARY KEY AUTOINCREMENT,
       user_id    INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
       name       TEXT NOT NULL,
       query      TEXT NOT NULL,
       created_at TEXT NOT NULL,
       UNIQUE (user_id, name)
     );",
    // 38: which projects use which assets, as each `hoard sync` reports its hoard.lock (see `projects`).
    "CREATE TABLE projects (
       id         INTEGER PRIMARY KEY AUTOINCREMENT,
       name       TEXT NOT NULL UNIQUE COLLATE NOCASE,
       synced_at  TEXT NOT NULL,
       synced_by  TEXT
     );
     CREATE TABLE project_assets (
       project_id INTEGER NOT NULL REFERENCES projects(id) ON DELETE CASCADE,
       asset_id   TEXT NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
       path       TEXT NOT NULL,
       PRIMARY KEY (project_id, asset_id)
     );
     CREATE INDEX project_assets_asset ON project_assets(asset_id);",
    // 39: "more like this" for sounds (see `sounds`): an acoustic descriptor per audio file, keyed by its blob.
    "CREATE TABLE sounds (
       hash       TEXT PRIMARY KEY,
       version    INTEGER NOT NULL,
       descriptor BLOB NOT NULL
     ) WITHOUT ROWID;",
    // 40: accounts whose sign-in a directory (LDAP, Active Directory) or an OAuth provider checks (see `signin`).
    // They have no password of their own (an empty hash, which never matches).
    "ALTER TABLE users ADD COLUMN source TEXT NOT NULL DEFAULT 'internal' CHECK (source IN ('internal', 'ldap', 'oauth'));",
    // 41: who an OAuth account is at its provider (issuer and `sub`), so a name there can't stand in for them. Tokens
    // go with the account that made them.
    "ALTER TABLE users ADD COLUMN subject TEXT;
     CREATE UNIQUE INDEX users_subject ON users(subject) WHERE subject IS NOT NULL;
     DELETE FROM access_tokens WHERE created_by IS NULL;",
    // 42: big files upload as fixed-size parts, several at once and in any order (see `uploads`), so what's arrived
    // is a set of parts rather than a length. A file that was part-way through starts over.
    "CREATE TABLE upload_parts (
       pack_id TEXT NOT NULL REFERENCES packs(id) ON DELETE CASCADE,
       path    TEXT NOT NULL,
       part    INTEGER NOT NULL,
       bytes   INTEGER NOT NULL,
       PRIMARY KEY (pack_id, path, part)
     ) WITHOUT ROWID;
     UPDATE upload_files SET received = 0 WHERE received < size;",
    // 43: "favourites" is spelled the American way.
    "ALTER TABLE favourites RENAME TO favorites;
     DROP INDEX favourites_asset;
     CREATE INDEX favorites_asset ON favorites(asset_id);",
    // 44: packs are tagged again where the tagger now says more or groups differently: words in brackets in a path
    // and a sound's artist are tags, Illustrator files are pictures, drawings are never material maps, and a
    // lettered series (`character_a`, `character_d`) isn't a material.
    "UPDATE packs SET status = 'ingesting'
       WHERE status = 'ready' AND archived_at IS NULL
         AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = packs.id
                     AND (a.ext IN ('ai', 'svg', 'svgz') OR a.path LIKE '%(%' OR a.path LIKE '%[%'
                          OR json_extract(a.meta, '$.artist') IS NOT NULL
                          OR (a.ext = 'material' AND json_extract(a.meta, '$.material_maps') IS NOT NULL)))
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = packs.id AND j.status IN ('queued', 'running'));
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'retag', id, '{\"then_llm\":false}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ingesting'
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = p.id AND j.status IN ('queued', 'running'));",
    // 45: vector art (SVG, Illustrator, Affinity Designer, EPS) is a kind of its own rather than a texture. A library
    // location that takes textures takes it too, so nothing has to move.
    "UPDATE assets SET kind = 'vector',
            category = CASE WHEN category = 'textures' THEN 'vector' ELSE category END
       WHERE kind = 'texture' AND ext IN ('svg', 'svgz', 'ai', 'afdesign', 'eps');
     UPDATE OR IGNORE asset_tags SET tag = 'kind:vector'
       WHERE tag = 'kind:texture' AND asset_id IN (SELECT id FROM assets WHERE kind = 'vector');
     DELETE FROM asset_tags WHERE tag = 'kind:texture' AND asset_id IN (SELECT id FROM assets WHERE kind = 'vector');
     DELETE FROM assets_fts WHERE asset_id IN (SELECT id FROM assets WHERE kind = 'vector');
     INSERT INTO assets_fts (asset_id, name, words, category, description, tags)
       SELECT a.id, a.name, a.words, COALESCE(a.category, ''),
              concat_ws(' ', a.description, a.source_description, a.ai_description),
              COALESCE((SELECT group_concat(replace(replace(tag, ':', ' '), '-', ' '), ' ')
                        FROM asset_tags t WHERE t.asset_id = a.id), '')
       FROM assets a WHERE a.kind = 'vector';
     UPDATE locations SET kinds = json_insert(kinds, '$[#]', 'vector')
       WHERE EXISTS (SELECT 1 FROM json_each(locations.kinds) WHERE value = 'texture');",
    // 46: Hoard reads ASCII FBX (and hands Blender a binary copy) and 3DS (no longer sent to Blender, whose 3DS
    // importer isn't shipped since 4.2). Packs with either are analyzed again, for thumbnails; packs where Blender
    // refused an FBX are converted again; and the 3DS conversion failures are gone.
    "UPDATE packs SET status = 'ingesting'
       WHERE status = 'ready' AND archived_at IS NULL
         AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = packs.id
                     AND (a.ext = '3ds' OR (a.ext = 'fbx' AND json_extract(a.meta, '$.fbx_ascii'))))
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = packs.id AND j.status IN ('queued', 'running'));
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'retag', id, '{\"then_llm\":false}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ingesting'
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = p.id AND j.status IN ('queued', 'running'));
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'convert', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status IN ('ready', 'ingesting') AND p.archived_at IS NULL
         AND EXISTS (SELECT 1 FROM issues i WHERE i.kind = 'convert' AND i.pack_id = p.id
                     AND lower(i.subject) LIKE '%.fbx')
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = p.id AND j.kind = 'convert'
                           AND j.status IN ('queued', 'running'));
     DELETE FROM issues WHERE kind = 'convert' AND lower(subject) LIKE '%.3ds';",
    // 47: sprite atlases' sprites are assets of their own. Packs with a file that may be an atlas are looked
    // through for them.
    "INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready' AND p.archived_at IS NULL
         AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id AND a.ext IN ('xml', 'json', 'atlas', 'plist'))
         AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id AND a.kind = 'texture')
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = p.id AND j.status IN ('queued', 'running'));",
    // 48: meshopt-compressed glTF and GLB models are drawn. Packs with a glTF or GLB model that has no thumbnail
    // are analyzed again.
    "UPDATE packs SET status = 'ingesting'
       WHERE status = 'ready' AND archived_at IS NULL
         AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = packs.id AND a.kind = 'model'
                     AND a.ext IN ('gltf', 'glb') AND a.thumb_hash IS NULL)
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = packs.id AND j.status IN ('queued', 'running'));
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'retag', id, '{\"then_llm\":false}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ingesting'
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = p.id AND j.status IN ('queued', 'running'));",
    // 49: Blender converts only the formats Hoard can't read (.blend, Collada, Alembic, X3D). Its FBX importer
    // made textures with an alpha channel see-through, so the GLBs it made of anything else are dropped (Hoard
    // builds its own) and their conversion failures go. The browser now shows OBJ through Hoard's GLB too, since
    // its own OBJ reader spilled concave polygons over their neighbors. Thumbnails the browser drew from either
    // are drawn again.
    "CREATE TEMP TABLE redraw AS SELECT id, pack_id FROM assets a
       WHERE a.thumb_source IS NOT NULL AND a.kind = 'model'
         AND (a.ext = 'obj' OR (a.ext NOT IN ('blend', 'dae', 'abc', 'x3d')
              AND EXISTS (SELECT 1 FROM derivatives d WHERE d.asset_id = a.id AND d.kind = 'glb')));
     UPDATE assets SET thumb_source = NULL WHERE id IN (SELECT id FROM temp.redraw);
     UPDATE packs SET status = 'ingesting'
       WHERE status = 'ready' AND archived_at IS NULL AND id IN (SELECT pack_id FROM temp.redraw)
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = packs.id AND j.status IN ('queued', 'running'));
     DROP TABLE temp.redraw;
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'retag', id, '{\"then_llm\":false}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ingesting'
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = p.id AND j.status IN ('queued', 'running'));
     DELETE FROM derivatives WHERE kind = 'glb'
       AND asset_id IN (SELECT id FROM assets WHERE ext NOT IN ('blend', 'dae', 'abc', 'x3d'));
     DELETE FROM issues WHERE kind = 'convert' AND lower(subject) NOT LIKE '%.blend'
       AND lower(subject) NOT LIKE '%.dae' AND lower(subject) NOT LIKE '%.abc' AND lower(subject) NOT LIKE '%.x3d';",
    // 50: Unity materials (.mat) are read into materials, and a texture is guessed for a model only from the model's
    // own part of the pack. Packs with either are read again; thumbnails the browser drew with a guessed texture on
    // are drawn again.
    "CREATE TEMP TABLE redo AS SELECT DISTINCT a.pack_id FROM assets a
       WHERE a.ext = 'mat' OR EXISTS (SELECT 1 FROM asset_links l WHERE l.from_id = a.id AND l.rel = 'guess');
     UPDATE assets SET thumb_source = NULL WHERE thumb_source IS NOT NULL
       AND EXISTS (SELECT 1 FROM asset_links l WHERE l.from_id = assets.id AND l.rel = 'guess');
     UPDATE packs SET status = 'ingesting'
       WHERE status = 'ready' AND archived_at IS NULL AND id IN (SELECT pack_id FROM temp.redo)
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = packs.id AND j.status IN ('queued', 'running'));
     DROP TABLE temp.redo;
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'retag', id, '{\"then_llm\":false}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ingesting'
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = p.id AND j.status IN ('queued', 'running'));",
    // 51: polysmelt paints a texture found by name only on a model whose materials are plain, and takes it only from
    // the model's part of the pack. Models with a texture whose file name starts with theirs (any that might have
    // been painted) are drawn again and their GLB downloads made again.
    "CREATE TEMP TABLE named AS SELECT id, pack_id, kind, ext,
            lower(substr(path, length(rtrim(path, replace(path, '/', ''))) + 1)) AS file
       FROM assets WHERE kind = 'texture' OR (kind = 'model' AND ext IN ('obj', 'fbx', '3ds'));
     CREATE INDEX temp.named_file ON named(pack_id, kind, file);
     CREATE TEMP TABLE guessed AS SELECT m.id, m.pack_id FROM
         (SELECT id, pack_id, substr(file, 1, length(file) - length(ext) - 1) AS stem FROM temp.named
           WHERE kind = 'model') m
       WHERE length(m.stem) >= 3 AND EXISTS (SELECT 1 FROM temp.named t
         WHERE t.pack_id = m.pack_id AND t.kind = 'texture' AND t.file >= m.stem AND t.file < m.stem || char(1114111));
     DROP TABLE temp.named;
     DELETE FROM derivatives WHERE kind LIKE 'as:glb:%' AND asset_id IN (SELECT id FROM temp.guessed);
     UPDATE packs SET status = 'ingesting'
       WHERE status = 'ready' AND archived_at IS NULL AND id IN (SELECT pack_id FROM temp.guessed)
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = packs.id AND j.status IN ('queued', 'running'));
     DROP TABLE temp.guessed;
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'retag', id, '{\"then_llm\":false}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ingesting'
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = p.id AND j.status IN ('queued', 'running'));",
    // 52: Wavefront materials with a color and no maps become swatches, and `.mtl` files are drawn as their
    // materials. Packs with `.mtl` files look for materials again.
    "INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready'
        AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id AND a.ext = 'mtl')
        AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind = 'materials' AND j.pack_id = p.id);",
    // 53: a model wears the Unity materials its material slots name, or that its importer's `.meta` puts in them
    // (`unity_remaps`, read as packs are unpacked). Packs with `.mat` files look for materials again.
    "CREATE TABLE IF NOT EXISTS unity_remaps (
         pack_id TEXT NOT NULL REFERENCES packs(id) ON DELETE CASCADE,
         path    TEXT NOT NULL,
         slot    TEXT NOT NULL,
         guid    TEXT NOT NULL,
         PRIMARY KEY (pack_id, path, slot)
     ) WITHOUT ROWID;
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready'
        AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id AND a.ext = 'mat')
        AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind = 'materials' AND j.pack_id = p.id
                          AND j.status IN ('queued', 'running'));",
    // 54: polysmelt 0.11.3 takes a texture found by name only from beside or above the model or from a folder named
    // for textures, picks the nearest of several the same way every time, finds `../` and absolute paths' textures
    // nearest the model, embeds a texture named twice once, refuses ASCII FBX written with decimal commas, and widens
    // indices WebGL 2 would draw as a restart. Every 3D viewer and GLB download is made again when next asked for,
    // and models that might have been painted with a texture found by name are drawn again.
    "DELETE FROM derivatives WHERE kind LIKE 'as:view:%' OR kind LIKE 'as:glb:%';
     CREATE TEMP TABLE named AS SELECT id, pack_id, kind, ext,
            lower(substr(path, length(rtrim(path, replace(path, '/', ''))) + 1)) AS file
       FROM assets WHERE kind = 'texture' OR (kind = 'model' AND ext IN ('obj', 'fbx', '3ds'));
     CREATE INDEX temp.named_file ON named(pack_id, kind, file);
     CREATE TEMP TABLE guessed AS SELECT m.id, m.pack_id FROM
         (SELECT id, pack_id, substr(file, 1, length(file) - length(ext) - 1) AS stem FROM temp.named
           WHERE kind = 'model') m
       WHERE length(m.stem) >= 3 AND EXISTS (SELECT 1 FROM temp.named t
         WHERE t.pack_id = m.pack_id AND t.kind = 'texture' AND t.file >= m.stem AND t.file < m.stem || char(1114111));
     DROP TABLE temp.named;
     UPDATE packs SET status = 'ingesting'
       WHERE status = 'ready' AND archived_at IS NULL AND id IN (SELECT pack_id FROM temp.guessed)
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = packs.id AND j.status IN ('queued', 'running'));
     DROP TABLE temp.guessed;
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'retag', id, '{\"then_llm\":false}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ingesting'
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = p.id AND j.status IN ('queued', 'running'));",
    // 55: polysmelt 0.12.0 turns STL models from Z up, as printing has them, to Y up. Their 3D viewers and GLB
    // downloads are made again when next asked for, and packs with STL models are drawn again.
    "DELETE FROM derivatives WHERE (kind LIKE 'as:view:%' OR kind LIKE 'as:glb:%')
       AND asset_id IN (SELECT id FROM assets WHERE ext = 'stl');
     UPDATE packs SET status = 'ingesting'
       WHERE status = 'ready' AND archived_at IS NULL
         AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = packs.id AND a.ext = 'stl' AND a.kind = 'model')
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = packs.id AND j.status IN ('queued', 'running'));
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'retag', id, '{\"then_llm\":false}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ingesting'
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = p.id AND j.status IN ('queued', 'running'));",
    // 56: a pack's models can be turned to stand up and face forward (`Facing`), for files that don't say which
    // way is which.
    "ALTER TABLE packs ADD COLUMN model_turn INTEGER NOT NULL DEFAULT 0;
     ALTER TABLE packs ADD COLUMN model_tilt INTEGER NOT NULL DEFAULT 0;",
    // 57: a model's skeleton and clips (`animations::Rig`, as JSON), from which clips shipped in files of their own
    // become animations linked to the characters they fit. Packs with skinned or animated models, or .blend files,
    // are read again.
    "CREATE TABLE IF NOT EXISTS rigs (
         asset_id TEXT PRIMARY KEY REFERENCES assets(id) ON DELETE CASCADE,
         rig      TEXT NOT NULL
     ) WITHOUT ROWID;
     UPDATE packs SET status = 'ingesting'
       WHERE status = 'ready' AND archived_at IS NULL
         AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = packs.id AND a.kind = 'model'
                       AND (a.ext = 'blend' OR json_extract(a.meta, '$.has_deformers') = 1
                            OR json_extract(a.meta, '$.has_animation') = 1 OR json_extract(a.meta, '$.skins') > 0
                            OR json_extract(a.meta, '$.animations') > 0))
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = packs.id AND j.status IN ('queued', 'running'));
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'retag', id, '{\"then_llm\":false}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ingesting'
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = p.id AND j.status IN ('queued', 'running'));",
    // 58: a model whose file says it has no clips (or no skin) isn't tagged animated (or rigged) for its folders'
    // names, as every hat in "Animated Characters Bundle" was.
    "CREATE TEMP TABLE guessed AS
       SELECT t.asset_id, t.tag FROM asset_tags t JOIN assets a ON a.id = t.asset_id
        WHERE a.kind = 'model' AND t.source = 'rule'
          AND ((t.tag = 'animated'
                AND (json_type(a.meta, '$.animations') IS NOT NULL OR json_type(a.meta, '$.has_animation') IS NOT NULL)
                AND COALESCE(json_extract(a.meta, '$.animations'), 0) = 0
                AND COALESCE(json_extract(a.meta, '$.has_animation'), 0) = 0)
            OR (t.tag = 'rigged'
                AND (json_type(a.meta, '$.skins') IS NOT NULL OR json_type(a.meta, '$.has_deformers') IS NOT NULL)
                AND COALESCE(json_extract(a.meta, '$.skins'), 0) = 0
                AND COALESCE(json_extract(a.meta, '$.has_deformers'), 0) = 0));
     DELETE FROM asset_tags WHERE (asset_id, tag) IN (SELECT asset_id, tag FROM guessed);
     DELETE FROM assets_fts WHERE asset_id IN (SELECT asset_id FROM guessed);
     INSERT INTO assets_fts (asset_id, name, words, category, description, tags)
       SELECT a.id, a.name, a.words, COALESCE(a.category, ''),
              concat_ws(' ', a.description, a.source_description, a.ai_description),
              COALESCE((SELECT group_concat(replace(replace(tag, ':', ' '), '-', ' '), ' ')
                        FROM asset_tags t WHERE t.asset_id = a.id), '')
       FROM assets a WHERE a.id IN (SELECT DISTINCT asset_id FROM guessed);
     DROP TABLE guessed;",
    // 59: a model wears a Unity material named after its slot only from its own Unity project, or its own part of
    // the pack, not from another kit in the same bundle, as Kenney's characters all wore one kit's skin. Packs where
    // models wear such materials look for materials again, which redraws the thumbnails dressed in the wrong one.
    "INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready'
        AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id AND a.kind = 'model'
                      AND json_extract(a.meta, '$.material_slots') IS NOT NULL)
        AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind = 'materials' AND j.pack_id = p.id
                          AND j.status IN ('queued', 'running'));",
    // 60: conversion rules (`reformat.rs`). A model a rule converted was turned upright as it was written
    // (`upright`), so its pack's facing no longer applies to it; one put back as it was (`kept_formats`) is left
    // alone by the rules from then on.
    "ALTER TABLE asset_origin ADD COLUMN upright INTEGER NOT NULL DEFAULT 0;
     CREATE TABLE IF NOT EXISTS kept_formats (
         asset_id TEXT PRIMARY KEY REFERENCES assets(id) ON DELETE CASCADE
     ) WITHOUT ROWID;",
    // 61: an atlas file is a sprite sheet (`spritesheet`), kept whole, rather than its sprites cut into assets of
    // their own. The sprites cut before are dropped, and packs with a file that may be an atlas (Godot's `.tres`
    // now too) are looked through again.
    "DELETE FROM assets_fts WHERE asset_id IN (SELECT id FROM assets WHERE json_extract(meta, '$.sprite') IS NOT NULL);
     DELETE FROM assets WHERE json_extract(meta, '$.sprite') IS NOT NULL;
     DELETE FROM asset_links WHERE rel = 'sprite';
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready'
         AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id
                       AND lower(a.ext) IN ('xml', 'json', 'atlas', 'plist', 'tres'))
         AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id AND a.kind = 'texture')
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind = 'materials' AND j.pack_id = p.id
                           AND j.status IN ('queued', 'running'));",
    // 62: OBJ thumbnails drawn before OBJ models were read and drawn as they are now may be wrong. Every OBJ model's
    // thumbnail goes back to being the server's, packs with OBJ models are drawn again, and a browser draws its own
    // afresh the next time the model is opened.
    "UPDATE assets SET thumb_source = NULL WHERE kind = 'model' AND ext = 'obj' AND thumb_source IS NOT NULL;
     UPDATE packs SET status = 'ingesting'
       WHERE status = 'ready' AND archived_at IS NULL
         AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = packs.id AND a.kind = 'model' AND a.ext = 'obj')
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = packs.id AND j.status IN ('queued', 'running'));
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'retag', id, '{\"then_llm\":false}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ingesting'
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = p.id AND j.status IN ('queued', 'running'));",
    // 63: a sound whose file gives it a title that's only a number (Kenney's footsteps all say TITLE=1) was called
    // that number. Such names, where nobody typed them, become the file's name made readable: `footstep00.ogg` is
    // "Footstep 00".
    "CREATE TEMP TABLE numbered AS
       WITH f AS (SELECT id, COALESCE(ext, '') AS ext,
                         substr(path, length(rtrim(path, replace(path, '/', ''))) + 1) AS file
                    FROM assets WHERE human_edited = 0 AND name NOT GLOB '*[^0-9 ._#-]*'),
            s AS (SELECT id, trim(replace(replace(replace(
                    CASE WHEN ext <> '' AND lower(file) LIKE '%.' || lower(ext)
                         THEN substr(file, 1, length(file) - length(ext) - 1) ELSE file END,
                    '_', ' '), '-', ' '), '.', ' ')) AS stem FROM f),
            d AS (SELECT id, stem, rtrim(stem, '0123456789') AS head FROM s WHERE stem GLOB '*[A-Za-z]*')
       SELECT id, CASE WHEN head <> stem AND substr(head, -1) <> ' ' THEN head || ' ' || substr(stem, length(head) + 1)
                       ELSE stem END AS name FROM d;
     UPDATE assets SET name = (SELECT upper(substr(n.name, 1, 1)) || lower(substr(n.name, 2)) FROM numbered n
                                WHERE n.id = assets.id)
       WHERE id IN (SELECT id FROM numbered);
     DELETE FROM assets_fts WHERE asset_id IN (SELECT id FROM numbered);
     INSERT INTO assets_fts (asset_id, name, words, category, description, tags)
       SELECT a.id, a.name, a.words, COALESCE(a.category, ''),
              concat_ws(' ', a.description, a.source_description, a.ai_description),
              COALESCE((SELECT group_concat(replace(replace(tag, ':', ' '), '-', ' '), ' ')
                        FROM asset_tags t WHERE t.asset_id = a.id), '')
       FROM assets a WHERE a.id IN (SELECT id FROM numbered);
     DROP TABLE numbered;",
    // 64: a sheet's sprites that the pack has as loose images too are linked from it (`sprite`) and shown with it,
    // as its pages are, rather than each on its own in the grid. Packs with a sheet and other images are looked
    // through again.
    "INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready'
         AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id AND a.kind = 'sheet')
         AND (SELECT COUNT(*) FROM assets a WHERE a.pack_id = p.id AND a.kind = 'texture') > 1
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind = 'materials' AND j.pack_id = p.id
                           AND j.status IN ('queued', 'running'));",
    // 65: an asset the pack has in several formats (`house.skp` and `house.obj`, `click.wav` and `click.ogg`) is
    // one asset, its other formats linked from it (`format`) and hidden with it. Packs with files of one kind and
    // name in more than one format are looked through again.
    "INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready'
         AND EXISTS (SELECT 1 FROM (SELECT a.kind, lower(substr(a.path, length(rtrim(a.path, replace(a.path, '/', ''))) + 1,
                                          length(a.path) - length(rtrim(a.path, replace(a.path, '/', ''))) - length(a.ext) - 1)) AS stem,
                                          lower(a.ext) AS ext
                                     FROM assets a WHERE a.pack_id = p.id AND a.kind IN ('model', 'audio', 'font'))
                     GROUP BY kind, stem HAVING COUNT(DISTINCT ext) > 1)
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind = 'materials' AND j.pack_id = p.id
                           AND j.status IN ('queued', 'running'));",
    // 66: a tile sheet that comes with a note of its grid rather than an atlas (Kenney's `Tilesheet.txt`: "Tile size
    // 16px × 16px, Space between tiles 1px") is a sprite sheet too, cut into its tiles. Packs with a text file and
    // other images are looked through again.
    "INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready'
         AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id AND lower(a.ext) = 'txt')
         AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id AND a.kind = 'texture')
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind = 'materials' AND j.pack_id = p.id
                           AND j.status IN ('queued', 'running'));",
    // 67: Tiled tilesets (`.tsx`, `.tsj`, or a tileset saved as `.json`) are sprite sheets of their tiles. Packs with
    // one are looked through again.
    "INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready'
         AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id AND lower(a.ext) IN ('tsx', 'tsj', 'json'))
         AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id AND a.kind = 'texture')
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind = 'materials' AND j.pack_id = p.id
                           AND j.status IN ('queued', 'running'));",
    // 68: DragonBones texture atlases (`…_tex.json`) are sprite sheets. Packs with one are looked through again.
    "INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready'
         AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id AND lower(a.path) GLOB '*_tex.json')
         AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id AND a.kind = 'texture')
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind = 'materials' AND j.pack_id = p.id
                           AND j.status IN ('queued', 'running'));",
    // 69: Lottie animations (`.lottie`, or Bodymovin's `.json`) are vector drawings that play. Packs with a `.lottie`,
    // or a `.json` in a folder or with a name that says Lottie or Bodymovin, are read again.
    "UPDATE packs SET status = 'ingesting'
       WHERE status = 'ready' AND archived_at IS NULL
         AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = packs.id
                       AND (lower(a.ext) = 'lottie'
                            OR lower(a.ext) = 'json' AND (lower(a.path) LIKE '%lottie%' OR lower(a.path) LIKE '%bodymovin%')))
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = packs.id AND j.status IN ('queued', 'running'));
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'retag', id, '{\"then_llm\":false}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ingesting'
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = p.id AND j.status IN ('queued', 'running'));",
    // 70: Rive files (`.riv`) are vector animations played in the browser. Packs with one are read again.
    "UPDATE packs SET status = 'ingesting'
       WHERE status = 'ready' AND archived_at IS NULL
         AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = packs.id AND lower(a.ext) = 'riv')
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = packs.id AND j.status IN ('queued', 'running'));
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'retag', id, '{\"then_llm\":false}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ingesting'
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = p.id AND j.status IN ('queued', 'running'));",
    // 71: sound search (CLAP): each sound file's embedding.
    "CREATE TABLE sound_embeddings (hash TEXT PRIMARY KEY, model TEXT NOT NULL, vector BLOB NOT NULL) WITHOUT ROWID;",
    // 72: near copies (see `nearcopies`): a coarse print of each thumbnail and sound, filled in by their jobs.
    "ALTER TABLE looks ADD COLUMN print BLOB;
     ALTER TABLE sounds ADD COLUMN print BLOB;",
    // 73: image search moves to SigLIP 2, and searches keep using CLIP's embeddings until every thumbnail is
    // relearned, so a thumbnail can have one of each.
    "CREATE TABLE embeddings_by_model (
       thumb_hash TEXT NOT NULL,
       model      TEXT NOT NULL,
       vector     BLOB NOT NULL,
       PRIMARY KEY (thumb_hash, model)
     ) WITHOUT ROWID;
     INSERT INTO embeddings_by_model (thumb_hash, model, vector) SELECT thumb_hash, model, vector FROM embeddings;
     DROP TABLE embeddings;
     ALTER TABLE embeddings_by_model RENAME TO embeddings;",
    // 74: watched packs: the modified time of each folder in them, so a rescan can tell the packs whose files were
    // added, removed or renamed without listing them.
    "ALTER TABLE packs ADD COLUMN dir_times TEXT;",
    // 75: each take of a file of many is an asset of its own (see `takes`), found by the file it came from.
    "CREATE INDEX assets_take_of ON assets (json_extract(meta, '$.take_of'));",
    // 76: each person's dragon hoard (see `me`): how many assets of each kind they've collected, as JSON.
    "ALTER TABLE users ADD COLUMN hoard_seen TEXT;",
    // 77: browsing newest first reads a page of the library in order instead of sorting all of it.
    "CREATE INDEX assets_created ON assets (created_at DESC, path);",
    // 78: the version of the store page reader that wrote a pack's store text (`context::STORE_READER`), none where
    // a person typed it. Text from before is 0: it's read again only if it's still what the first reader made of the
    // page, so text someone typed or changed stays.
    "ALTER TABLE pack_context ADD COLUMN store_text_read INTEGER;
     UPDATE pack_context SET store_text_read = 0 WHERE store_text IS NOT NULL AND store_url IS NOT NULL;",
    // 79: who registered an upload last (see `uploads::abort`): canceling an older registration of it leaves it be.
    "ALTER TABLE upload_meta ADD COLUMN claim TEXT;",
    // 80: each asset's row in the search index, by number (see `reindex_asset`). Its asset_id column can't be looked
    // up, so finding the row by that read the whole index, once per asset written. Rows of assets that are gone, or
    // a second row of one, are dropped; and an asset's row goes with it.
    "ALTER TABLE assets ADD COLUMN fts_row INTEGER;
     CREATE TEMP TABLE fts_rows AS
         SELECT f.asset_id AS id, max(f.rowid) AS row FROM assets_fts f JOIN assets a ON a.id = f.asset_id
         GROUP BY f.asset_id;
     DELETE FROM assets_fts WHERE rowid NOT IN (SELECT row FROM temp.fts_rows);
     UPDATE assets SET fts_row = r.row FROM temp.fts_rows r WHERE r.id = assets.id;
     DROP TABLE temp.fts_rows;
     CREATE TRIGGER assets_fts_gone AFTER DELETE ON assets WHEN old.fts_row IS NOT NULL BEGIN
         DELETE FROM assets_fts WHERE rowid = old.fts_row;
     END;",
    // 81: a take that has no mesh of its own was played on another pack's character, or on nothing, and a browser
    // drew it so (often blank). Its file's picture stands in again until it's drawn on the file it came from.
    "UPDATE assets SET thumb_source = NULL,
         thumb_hash = (SELECT f.thumb_hash FROM assets f WHERE f.id = json_extract(assets.meta, '$.take_of'))
       WHERE json_extract(meta, '$.take_of') IS NOT NULL AND thumb_source IN ('browser', 'browser-partial');",
    // 82: whether another asset needs an asset as its data, by a link or as a material's map, kept with it, the links
    // and maps keeping it up to date: a search hiding supporting files (see `db::SUPPORTING`) asked that of every asset
    // it went through. And indexes to sort by name and by size, and to find an asset by its row in the search index.
    concat!(
        "ALTER TABLE assets ADD COLUMN supports INTEGER NOT NULL DEFAULT 0;
         UPDATE assets SET supports = 1 WHERE ",
        needed_82!(),
        ";
         CREATE TRIGGER asset_links_added AFTER INSERT ON asset_links BEGIN
             UPDATE assets SET supports = ",
        needed_82!(),
        " WHERE id = new.to_id;
         END;
         CREATE TRIGGER asset_links_gone AFTER DELETE ON asset_links BEGIN
             UPDATE assets SET supports = ",
        needed_82!(),
        " WHERE id = old.to_id;
         END;
         CREATE TRIGGER asset_links_changed AFTER UPDATE ON asset_links BEGIN
             UPDATE assets SET supports = ",
        needed_82!(),
        " WHERE id IN (old.to_id, new.to_id);
         END;
         CREATE TRIGGER material_maps_added AFTER INSERT ON material_maps BEGIN
             UPDATE assets SET supports = ",
        needed_82!(),
        " WHERE id = new.texture_id;
         END;
         CREATE TRIGGER material_maps_gone AFTER DELETE ON material_maps BEGIN
             UPDATE assets SET supports = ",
        needed_82!(),
        " WHERE id = old.texture_id;
         END;
         CREATE TRIGGER material_maps_changed AFTER UPDATE ON material_maps BEGIN
             UPDATE assets SET supports = ",
        needed_82!(),
        " WHERE id IN (old.texture_id, new.texture_id);
         END;
         CREATE TRIGGER assets_supports_kind AFTER UPDATE OF kind, ext ON assets
           WHEN old.kind IS NOT new.kind OR old.ext IS NOT new.ext BEGIN
             UPDATE assets SET supports = ",
        needed_82!(),
        " WHERE id = new.id OR id IN (SELECT to_id FROM asset_links WHERE from_id = new.id AND rel = 'texture');
         END;
         CREATE INDEX assets_name ON assets (name COLLATE NOCASE);
         CREATE INDEX assets_fts_row ON assets (fts_row);
         CREATE INDEX blobs_size ON blobs (size);"
    ),
    // 83: how many assets of each kind a pack has, their bytes and how many are Unreal packages, kept by the assets
    // as they come and go: the pack list counted them all again for every pack each time it was shown. And an index
    // to pick a pack's cover from (`db::list_packs`).
    "CREATE TABLE pack_kinds (
         pack_id TEXT NOT NULL,
         kind    TEXT NOT NULL,
         assets  INTEGER NOT NULL,
         bytes   INTEGER NOT NULL,
         unreal  INTEGER NOT NULL,
         PRIMARY KEY (pack_id, kind)
     ) WITHOUT ROWID;
     INSERT INTO pack_kinds (pack_id, kind, assets, bytes, unreal)
       SELECT a.pack_id, a.kind, COUNT(*), COALESCE(SUM(b.size), 0), SUM(a.ext IN ('uasset', 'umap'))
         FROM assets a LEFT JOIN blobs b ON b.hash = a.blob_hash GROUP BY a.pack_id, a.kind;
     CREATE TRIGGER pack_kinds_added AFTER INSERT ON assets BEGIN
         INSERT INTO pack_kinds (pack_id, kind, assets, bytes, unreal)
           VALUES (new.pack_id, new.kind, 1, COALESCE((SELECT size FROM blobs WHERE hash = new.blob_hash), 0),
                   new.ext IN ('uasset', 'umap'))
           ON CONFLICT (pack_id, kind) DO UPDATE SET
             assets = assets + 1, bytes = bytes + excluded.bytes, unreal = unreal + excluded.unreal;
     END;
     CREATE TRIGGER pack_kinds_gone AFTER DELETE ON assets BEGIN
         UPDATE pack_kinds SET assets = assets - 1,
             bytes = bytes - COALESCE((SELECT size FROM blobs WHERE hash = old.blob_hash), 0),
             unreal = unreal - (old.ext IN ('uasset', 'umap'))
           WHERE pack_id = old.pack_id AND kind = old.kind;
         DELETE FROM pack_kinds WHERE pack_id = old.pack_id AND kind = old.kind AND assets <= 0;
     END;
     CREATE TRIGGER pack_kinds_changed AFTER UPDATE OF pack_id, kind, blob_hash, ext ON assets
       WHEN old.pack_id IS NOT new.pack_id OR old.kind IS NOT new.kind OR old.blob_hash IS NOT new.blob_hash
         OR old.ext IS NOT new.ext BEGIN
         UPDATE pack_kinds SET assets = assets - 1,
             bytes = bytes - COALESCE((SELECT size FROM blobs WHERE hash = old.blob_hash), 0),
             unreal = unreal - (old.ext IN ('uasset', 'umap'))
           WHERE pack_id = old.pack_id AND kind = old.kind;
         DELETE FROM pack_kinds WHERE pack_id = old.pack_id AND kind = old.kind AND assets <= 0;
         INSERT INTO pack_kinds (pack_id, kind, assets, bytes, unreal)
           VALUES (new.pack_id, new.kind, 1, COALESCE((SELECT size FROM blobs WHERE hash = new.blob_hash), 0),
                   new.ext IN ('uasset', 'umap'))
           ON CONFLICT (pack_id, kind) DO UPDATE SET
             assets = assets + 1, bytes = bytes + excluded.bytes, unreal = unreal + excluded.unreal;
     END;
     CREATE INDEX assets_cover ON assets (pack_id, kind, path) WHERE thumb_hash IS NOT NULL;",
    // 84: the few damaged or missing files and failed Unreal conversions, found without going through every file:
    // Settings → Issues looked for both each time it was opened.
    "CREATE INDEX blobs_bad ON blobs (hash) WHERE status <> 'ok';
     CREATE INDEX unreal_status_failed ON unreal_status (updated_at) WHERE status = 'failed';",
    // 85: the achievements earned, handed again at each start to whatever embeds the server and passes them on.
    "CREATE TABLE achievements (id TEXT PRIMARY KEY, unlocked_at TEXT NOT NULL) WITHOUT ROWID;",
    // 86: browsing a pack newest first reads a page of the pack in order (as 77 does the library's) instead of sorting
    // all of it: a pack of 120,000 took 0.63 s.
    "CREATE INDEX assets_pack_created ON assets (pack_id, created_at DESC, path);",
    // 87: polysmelt 0.13.2 turns an FBX's rotation keys the short way, as Blender and Maya do, where 0.13.0 read a
    // key baked past ±180° as written and swung the long way round between two keys. What was made from an animated
    // FBX is made again: its viewer and downloads when next asked for, its motion thumbnail and still when the
    // drawing next runs, and its takes when the server next starts (see `takes::backfill`).
    "DELETE FROM derivatives WHERE kind LIKE 'as:%' AND kind NOT LIKE 'as:thumb.avif:%'
       AND asset_id IN (SELECT a.id FROM assets a JOIN rigs r ON r.asset_id = a.id
                         WHERE a.ext = 'fbx' AND json_array_length(r.rig, '$.clips') > 0);
     DELETE FROM derivatives WHERE kind IN ('motion', 'still')
       AND asset_id IN (SELECT id FROM assets WHERE kind = 'animation' AND ext = 'fbx');
     UPDATE assets SET meta = json_set(meta, '$.take_from', '')
       WHERE json_extract(meta, '$.take_of') IN (SELECT id FROM assets WHERE ext = 'fbx');",
    // 88: a pack uploaded again goes into the pack it already is (new files added, changed ones replaced) instead of
    // becoming a copy; the upload remembers which pack it's for until it's complete.
    "ALTER TABLE upload_meta ADD COLUMN merge_into TEXT;",
    // 89: Unreal stores a package's thumbnail, and a texture's PNG source, with red and blue swapped (its BGRA pixels
    // compressed as RGBA), and they were shown as stored, so a red asset looked blue. Packs with Unreal packages are
    // read again, which draws their thumbnails again.
    "UPDATE packs SET status = 'ingesting'
       WHERE status = 'ready' AND archived_at IS NULL
         AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = packs.id AND lower(a.ext) IN ('uasset', 'umap'))
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = packs.id AND j.status IN ('queued', 'running'));
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'retag', id, '{\"then_llm\":false}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ingesting'
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = p.id AND j.status IN ('queued', 'running'));",
    // 90: what a converted asset came from is never forgotten. `blob_hash` is the original only while it's kept;
    // `orig_hash` is its hash for good, kept after the original is discarded. `converter` is which code, at which
    // revision, made the file and how ("hoard-unreal r2: PNG source, red and blue put right"), each later conversion
    // added after "; then ". NULL for files made before this was recorded, of which only `notes` tells.
    "ALTER TABLE asset_origin ADD COLUMN orig_hash TEXT;
     ALTER TABLE asset_origin ADD COLUMN converter TEXT;
     UPDATE asset_origin SET orig_hash = blob_hash;",
    // 91: textures Hoard's reader converted before hoard-unreal r2 have red and blue swapped where Unreal stored the
    // source as an 8-bit PNG. Each is listed with the file it has now; `unreal_recolour` puts them right at start,
    // from the original where it's kept or else from the PNG itself, and only while the asset still has that file.
    "CREATE TABLE unreal_recolour (asset_id TEXT PRIMARY KEY, blob_hash TEXT NOT NULL) WITHOUT ROWID;
     INSERT INTO unreal_recolour (asset_id, blob_hash)
       SELECT a.id, a.blob_hash FROM asset_origin o JOIN assets a ON a.id = o.asset_id
       WHERE o.method = 'native' AND o.class = 'Texture2D' AND lower(a.ext) = 'png';",
    // 92: the library can be put in order by when each asset last changed, either way, as it can by when it came.
    "CREATE INDEX assets_updated ON assets(updated_at DESC, path);",
    // 93: and packs by when anything in them last changed, which is looked up for each pack the list shows.
    "CREATE INDEX assets_pack_updated ON assets(pack_id, updated_at);",
    // 94: editing an asset. `reviewed_at` is when a person said its details are right: the taggers then leave it
    // alone. A rating out of 5, its own license and where it came from (for when they differ from its pack's), and
    // fields of anyone's own (`asset_fields`). A machine's tag a person turned down is remembered (`rejected_tags`,
    // with the source and confidence it had, to put it back) so retagging doesn't bring it back. Each change a
    // person, a rule, the AI or an app makes is written down (`asset_history`), to be undone. A tag can say what it
    // means and have a picture (`tag_info`), and go under broader ones (`tag_parents`). A saved search can be what
    // the library opens to.
    "ALTER TABLE assets ADD COLUMN reviewed_at TEXT;
     ALTER TABLE assets ADD COLUMN rating INTEGER;
     ALTER TABLE assets ADD COLUMN license TEXT;
     ALTER TABLE assets ADD COLUMN source_url TEXT;
     CREATE TABLE asset_fields (
       asset_id TEXT NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
       key      TEXT NOT NULL,
       value    TEXT NOT NULL,
       PRIMARY KEY (asset_id, key)
     ) WITHOUT ROWID;
     CREATE INDEX asset_fields_key ON asset_fields(key, value);
     CREATE TABLE rejected_tags (
       asset_id   TEXT NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
       tag        TEXT NOT NULL,
       source     TEXT NOT NULL,
       confidence REAL NOT NULL DEFAULT 1.0,
       at         TEXT NOT NULL,
       PRIMARY KEY (asset_id, tag)
     ) WITHOUT ROWID;
     CREATE TABLE asset_history (
       id       INTEGER PRIMARY KEY,
       asset_id TEXT NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
       field    TEXT NOT NULL,
       old      TEXT,
       new      TEXT,
       who      TEXT,
       source   TEXT NOT NULL,
       at       TEXT NOT NULL
     );
     CREATE INDEX asset_history_asset ON asset_history(asset_id, id);
     CREATE TABLE tag_info (tag TEXT PRIMARY KEY, description TEXT, image_id TEXT) WITHOUT ROWID;
     CREATE TABLE tag_parents (tag TEXT NOT NULL, parent TEXT NOT NULL, PRIMARY KEY (tag, parent)) WITHOUT ROWID;
     CREATE INDEX tag_parents_parent ON tag_parents(parent);
     ALTER TABLE saved_searches ADD COLUMN is_default INTEGER NOT NULL DEFAULT 0;",
    // 95: the library can be put in order by rating, best first, and narrowed to what's rated well enough.
    "CREATE INDEX assets_rating ON assets(rating);",
    // 96: browsing one kind newest first reads a page of that kind in order (as 77 does the library's) instead of
    // sorting all of it (a page of the textures of 300,000 assets took 100 ms, now under one). And an index for each foreign key that had none,
    // so deleting a pack, user, client or location doesn't read every row of the tables pointing at it.
    "DROP INDEX assets_kind;
     CREATE INDEX assets_kind_created ON assets (kind, created_at DESC, path);
     CREATE INDEX import_keys_pack ON import_keys (pack_id);
     CREATE INDEX sessions_user ON sessions (user_id);
     CREATE INDEX access_tokens_created_by ON access_tokens (created_by);
     CREATE INDEX oauth_grants_user ON oauth_grants (user_id);
     CREATE INDEX oauth_grants_client ON oauth_grants (client_id);
     CREATE INDEX issues_location ON issues (location_id);",
    // 97: each asset is found by its pack's name and tags too, and by `unreal` where its pack has Unreal packages,
    // in two columns of the search index of their own: `-sci-fi` leaves out everything in a pack called "Sci-Fi
    // Kit", and `-unreal` the FBX files and textures that come with Unreal packages. The index is made again with
    // them (an FTS5 table can't take a column), each row keeping its number; the pack keeps them up to date.
    concat!(
        "DROP TRIGGER assets_fts_gone;
         CREATE VIRTUAL TABLE assets_fts_next USING fts5(
             asset_id UNINDEXED, name, words, category, description, tags, pack_name, pack_tags,
             tokenize = 'unicode61 remove_diacritics 2'
         );
         CREATE TEMP TABLE pack_words AS SELECT p.id, p.name, ",
        pack_tags_97!("p.tags", "p.id"),
        " AS tags FROM packs p;
         INSERT INTO assets_fts_next (rowid, asset_id, name, words, category, description, tags, pack_name, pack_tags)
           SELECT f.rowid, f.asset_id, f.name, f.words, f.category, f.description, f.tags, COALESCE(w.name, ''), COALESCE(w.tags, '')
             FROM assets a JOIN assets_fts f ON f.rowid = a.fts_row LEFT JOIN temp.pack_words w ON w.id = a.pack_id;
         DROP TABLE temp.pack_words;
         DROP TABLE assets_fts;
         ALTER TABLE assets_fts_next RENAME TO assets_fts;
         CREATE TRIGGER assets_fts_gone AFTER DELETE ON assets WHEN old.fts_row IS NOT NULL BEGIN
             DELETE FROM assets_fts WHERE rowid = old.fts_row;
         END;
         CREATE TRIGGER packs_words_changed AFTER UPDATE OF name, tags ON packs
           WHEN old.name IS NOT new.name OR old.tags IS NOT new.tags BEGIN ",
        pack_words_97!("new.id"),
        " END;
         CREATE TRIGGER pack_kinds_unreal_added AFTER INSERT ON pack_kinds WHEN new.unreal > 0 BEGIN ",
        pack_words_97!("new.pack_id"),
        " END;
         CREATE TRIGGER pack_kinds_unreal_changed AFTER UPDATE OF unreal ON pack_kinds
           WHEN (old.unreal > 0) != (new.unreal > 0) BEGIN ",
        pack_words_97!("new.pack_id"),
        " END;
         CREATE TRIGGER pack_kinds_unreal_gone AFTER DELETE ON pack_kinds WHEN old.unreal > 0 BEGIN ",
        pack_words_97!("old.pack_id"),
        " END;"
    ),
    // 98: an animation is drawn in a tiled room scaled to its character, and the camera follows one that travels (a
    // fall, a run that goes somewhere) instead of backing off to take in everywhere it goes, which drew it a speck.
    // One that goes somewhere carries a small trail of where along its top. Its motion thumbnail and still are drawn
    // again.
    "DELETE FROM derivatives WHERE kind IN ('motion', 'still')
       AND asset_id IN (SELECT id FROM assets WHERE kind = 'animation');",
    // 99: a tile sheet whose note gives a space between tiles may have that space round its edge too (RTS Medieval's
    // `Tilesheet info.txt`: 64 px tiles with 32 px between them, and 32 px round the outside), and is cut into its tiles
    // all the same. Packs with a note about sheets that wasn't taken for one are looked through again.
    "INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready'
         AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id AND lower(a.ext) = 'txt' AND a.kind != 'sheet'
                       AND lower(a.path) LIKE '%sheet%')
         AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id AND a.kind = 'texture')
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind = 'materials' AND j.pack_id = p.id
                           AND j.status IN ('queued', 'running'));",
    // 100: Kenney's `License.txt` names the kit, says Kenney made it and gives its license (CC0), which the credits
    // then give. Packs with a `License.txt` have their store files read again.
    "INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'read_files', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready'
         AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id
                       AND (lower(a.path) = 'license.txt' OR lower(a.path) LIKE '%/license.txt'))
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind = 'read_files' AND j.pack_id = p.id
                           AND j.status IN ('queued', 'running'));",
    // 101: what's new in Hoard that each person has seen (see `me`), and whether they want new things pointed out, as
    // JSON, so a new browser doesn't light everything up again.
    "ALTER TABLE users ADD COLUMN news_seen TEXT;",
    // 102: one character for each skeleton, which its animations play on wherever they're shown (their thumbnails,
    // the viewer, a download with the character): the one chosen for it here, or else the one Hoard picks (see
    // `animations::plays_on`). `drawn_on` is the character each animation's thumbnail was drawn on, so choosing
    // another draws those again. Every animation is drawn again, on its skeleton's character.
    "CREATE TABLE skeleton_bodies (
       skeleton   TEXT PRIMARY KEY,
       asset_id   TEXT NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
       chosen_at  TEXT NOT NULL
     );
     CREATE INDEX skeleton_bodies_asset ON skeleton_bodies (asset_id);
     CREATE TABLE drawn_on (
       asset_id TEXT PRIMARY KEY REFERENCES assets(id) ON DELETE CASCADE,
       body_id  TEXT NOT NULL
     );
     CREATE INDEX drawn_on_body ON drawn_on (body_id);
     DELETE FROM derivatives WHERE kind IN ('motion', 'still')
       AND asset_id IN (SELECT id FROM assets WHERE kind = 'animation');",
    // 103: the camera stays on a character that goes anywhere at all (a walk of a step or two, not only a fall or a
    // long run), close in, instead of standing back to take in its whole way. Its motion thumbnail and still are
    // drawn again.
    "DELETE FROM derivatives WHERE kind IN ('motion', 'still')
       AND asset_id IN (SELECT id FROM assets WHERE kind = 'animation');",
    // 104: what's drawn is kept with which drawing of it it is (see `motion::DRAWN`), so a fix to how animations are
    // drawn draws them again in the background, each old one showing until its new one is in.
    "ALTER TABLE derivatives ADD COLUMN rev INTEGER NOT NULL DEFAULT 0;",
    // 105: each thumbnail is kept with how it was made: which drawing of its kind (`thumb_drawn`, see
    // `thumbs::DRAWN`), how many pixels across (`thumb_px`) and at what WebP quality (`thumb_q`, NULL for JPEG and
    // PNG from before WebP). `thumb_now` is what Settings asks for now and `thumb_drawing` each kind's current
    // drawing (`*` for the rest), kept by the server, so a thumbnail written anywhere is marked with them; those that differ are made
    // again in the background. The thumbnails there are were all drawn 256 across.
    "CREATE TABLE thumb_now (
       one INTEGER PRIMARY KEY CHECK (one = 1),
       px  INTEGER NOT NULL,
       q   INTEGER NOT NULL
     );
     INSERT INTO thumb_now (one, px, q) VALUES (1, 256, 75);
     CREATE TABLE thumb_drawing (
       kind TEXT PRIMARY KEY,
       rev  INTEGER NOT NULL
     );
     ALTER TABLE assets ADD COLUMN thumb_drawn INTEGER NOT NULL DEFAULT 0;
     ALTER TABLE assets ADD COLUMN thumb_px INTEGER;
     ALTER TABLE assets ADD COLUMN thumb_q INTEGER;
     UPDATE assets SET thumb_drawn = 1, thumb_px = 256 WHERE thumb_hash IS NOT NULL;
     CREATE TRIGGER assets_thumb_made AFTER UPDATE OF thumb_hash ON assets
       WHEN new.thumb_hash IS NOT NULL AND new.thumb_hash IS NOT old.thumb_hash BEGIN
       UPDATE assets SET thumb_drawn = COALESCE((SELECT rev FROM thumb_drawing WHERE kind = new.kind),
                                          (SELECT rev FROM thumb_drawing WHERE kind = '*'), 1),
                         thumb_px = (SELECT px FROM thumb_now), thumb_q = (SELECT q FROM thumb_now)
        WHERE id = new.id;
     END;
     CREATE TRIGGER assets_thumb_first AFTER INSERT ON assets WHEN new.thumb_hash IS NOT NULL BEGIN
       UPDATE assets SET thumb_drawn = COALESCE((SELECT rev FROM thumb_drawing WHERE kind = new.kind),
                                          (SELECT rev FROM thumb_drawing WHERE kind = '*'), 1),
                         thumb_px = (SELECT px FROM thumb_now), thumb_q = (SELECT q FROM thumb_now)
        WHERE id = new.id;
     END;",
    // 106: Collada, X3D, VRML, OFF, VRM and Gaussian splats are read by Hoard itself now. Those not converted by
    // Blender before are analyzed again in the background, for their thumbnails, sizes and kinds (a `.vrm` was data,
    // and is a model now).
    "INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'retag', a.pack_id, json_object('assets', json_group_array(a.id), 'then_llm', json('false')),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM assets a JOIN packs p ON p.id = a.pack_id
       WHERE p.status = 'ready' AND p.archived_at IS NULL AND a.archived_at IS NULL
         AND a.ext IN ('dae', 'zae', 'x3d', 'x3dv', 'x3dz', 'wrl', 'wrz', 'off', 'vrm', 'vrma', 'splat', 'spz')
         AND NOT EXISTS (SELECT 1 FROM derivatives d WHERE d.asset_id = a.id AND d.kind = 'glb')
       GROUP BY a.pack_id;",
    // 107: Tags that look alike but someone said are different, so they aren't offered for merging again (the first
    // A to Z in `a`).
    "CREATE TABLE tags_apart (a TEXT NOT NULL, b TEXT NOT NULL, PRIMARY KEY (a, b)) WITHOUT ROWID;",
    // 108: step 91's table is spelled the American way.
    "ALTER TABLE unreal_recolour RENAME TO unreal_recolor;",
    // 109: a pack's pictures of itself, for its cover (`db::packs::showcase`): images named or in a folder named as
    // previews, screenshots, promotional or marketing shots and the like, and not named as one of a material's maps.
    // As a CASE, so that each test is made only when the one before it passed: an AND or OR outside one makes both
    // of its sides, and testing every texture added against every map's name made adding textures much slower.
    "ALTER TABLE assets ADD COLUMN showcase INTEGER GENERATED ALWAYS AS (
         CASE
           WHEN kind IS NOT 'texture' THEN 0
           WHEN path LIKE '%preview%'
                 OR path LIKE '%screenshot%'
                 OR path LIKE '%promo%'
                 OR path LIKE '%marketing%'
                 OR path LIKE '%showcase%'
                 OR path LIKE '%thumbnail%'
                 OR path LIKE '%overview%'
                 OR path LIKE '%keyart%'
                 OR path LIKE '%key_art%'
                 OR path LIKE '%presentation%'
                 OR path LIKE '%renders/%'
                 OR path LIKE '%screens/%'
                 OR lower(path) GLOB 'cover.*'
                 OR lower(path) GLOB '*/cover.*'
                 OR lower(path) GLOB 'cover[ _-]*'
                 OR lower(path) GLOB '*/cover[ _-]*'
                 OR lower(path) GLOB 'sample.*'
                 OR lower(path) GLOB '*/sample.*' THEN
             CASE WHEN lower(path) GLOB '*[_ -]n.*'
                 OR lower(path) GLOB '*[_ -]nrm.*'
                 OR lower(path) GLOB '*[_ -]normal.*'
                 OR lower(path) GLOB '*[_ -]normalgl.*'
                 OR lower(path) GLOB '*[_ -]normaldx.*'
                 OR lower(path) GLOB '*[_ -]d.*'
                 OR lower(path) GLOB '*[_ -]diffuse.*'
                 OR lower(path) GLOB '*[_ -]albedo.*'
                 OR lower(path) GLOB '*[_ -]basecolor.*'
                 OR lower(path) GLOB '*[_ -]base_color.*'
                 OR lower(path) GLOB '*[_ -]color.*'
                 OR lower(path) GLOB '*[_ -]r.*'
                 OR lower(path) GLOB '*[_ -]rough.*'
                 OR lower(path) GLOB '*[_ -]roughness.*'
                 OR lower(path) GLOB '*[_ -]m.*'
                 OR lower(path) GLOB '*[_ -]metal.*'
                 OR lower(path) GLOB '*[_ -]metallic.*'
                 OR lower(path) GLOB '*[_ -]metalness.*'
                 OR lower(path) GLOB '*[_ -]ao.*'
                 OR lower(path) GLOB '*[_ -]occlusion.*'
                 OR lower(path) GLOB '*[_ -]orm.*'
                 OR lower(path) GLOB '*[_ -]arm.*'
                 OR lower(path) GLOB '*[_ -]h.*'
                 OR lower(path) GLOB '*[_ -]height.*'
                 OR lower(path) GLOB '*[_ -]disp.*'
                 OR lower(path) GLOB '*[_ -]displacement.*'
                 OR lower(path) GLOB '*[_ -]e.*'
                 OR lower(path) GLOB '*[_ -]emissive.*'
                 OR lower(path) GLOB '*[_ -]emission.*'
                 OR lower(path) GLOB '*[_ -]mask.*'
                 OR lower(path) GLOB '*[_ -]opacity.*'
                 OR lower(path) GLOB '*[_ -]alpha.*'
                 OR lower(path) GLOB '*[_ -]spec.*'
                 OR lower(path) GLOB '*[_ -]specular.*'
                 OR lower(path) GLOB '*[_ -]gloss.*' THEN 0 ELSE 1 END
           ELSE 0
         END
     ) VIRTUAL;
     CREATE INDEX assets_showcase ON assets (pack_id, path) WHERE showcase;",
    // 110: a rigged animation's thumbnail that a browser drew may show it on another character than the one its
    // skeleton plays on (the viewer's pick, or the one it played on before `plays_on`), and nothing said which. It
    // gives way to the server's drawing on its skeleton's character, and a browser draws it again on that one.
    "UPDATE assets SET thumb_source = NULL
      WHERE kind = 'animation' AND thumb_source IS NOT NULL
        AND EXISTS (SELECT 1 FROM rigs r WHERE r.asset_id = assets.id);",
    // 111: polysmelt 0.23.1 reads an FBX material that gives a transparent color but leaves its factor to the file's
    // template as the template says, where 0.23.0 took the color alone: Blender's exports (white over a factor of 0)
    // came out invisible, drawn as an empty thumbnail. What was made from an FBX is made again: its viewer, downloads
    // and far copy when next asked for, its thumbnail when the drawing next runs, the motion thumbnail and still of
    // an animation in one or drawn on a character in one, and its takes when the server next starts.
    "DELETE FROM derivatives WHERE kind LIKE 'as:%' AND kind NOT LIKE 'as:thumb.avif:%'
       AND asset_id IN (SELECT id FROM assets WHERE ext = 'fbx');
     DELETE FROM derivatives WHERE kind IN ('motion', 'still')
       AND asset_id IN (SELECT id FROM assets WHERE kind = 'animation' AND ext = 'fbx'
                        UNION SELECT d.asset_id FROM drawn_on d JOIN assets b ON b.id = d.body_id WHERE b.ext = 'fbx');
     UPDATE assets SET thumb_drawn = 0 WHERE ext = 'fbx' AND thumb_source IS NULL;
     UPDATE assets SET meta = json_set(meta, '$.take_from', '')
       WHERE json_extract(meta, '$.take_of') IN (SELECT id FROM assets WHERE ext = 'fbx');",
    // 112: a model was converted with the files it points at beside it only when it was a .gltf, .obj or .fbx, so a
    // .glb whose images are files of their own (a .gltf packed at import), or a USD or Collada file naming its
    // textures, made a viewer copy and downloads without them, and the viewer said they weren't found. What was
    // made from a model of another format that links to files is made again when next asked for.
    "DELETE FROM derivatives WHERE kind LIKE 'as:%' AND kind NOT LIKE 'as:thumb.avif:%'
       AND asset_id IN (SELECT a.id FROM assets a
                         WHERE a.kind IN ('model', 'animation') AND a.ext NOT IN ('gltf', 'obj', 'fbx')
                           AND EXISTS (SELECT 1 FROM asset_links l WHERE l.from_id = a.id));",
    // 113: polysmelt 0.23.2 reads a glTF whose Draco-compressed primitives share an accessor (as Blender's exporter
    // writes indices of the same count), which 0.23.1 refused: such a model got no thumbnail, viewer or takes. And the
    // thumbnail renderer reads WebP textures (`EXT_texture_webp`) and draws a model without an image it can't read,
    // where one such image cost the model its thumbnail. glTF models without a thumbnail are analyzed again in the
    // background; their takes are made when the server next starts, and their viewer when next asked for.
    "INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'retag', a.pack_id, json_object('assets', json_group_array(a.id), 'then_llm', json('false')),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM assets a JOIN packs p ON p.id = a.pack_id
       WHERE p.status = 'ready' AND p.archived_at IS NULL AND a.archived_at IS NULL
         AND a.kind = 'model' AND a.ext IN ('glb', 'gltf') AND a.thumb_hash IS NULL
       GROUP BY a.pack_id;",
    // 114: each model's size in meters, `dimensions` in its meta, is recorded as it's analyzed, so the mesh explorer
    // can lay models out at their true size before loading them. Models and animations analyzed before have none: a
    // light background job (`measure_models`) reads just their geometry and adds it, one job a pack. Only the formats
    // Hoard reads itself are listed, less the clip-only ones (BVH, VRMA), which draw nothing to measure; takes are
    // made from their files and aren't read on their own.
    "INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'measure_models', a.pack_id, json_object('assets', json_group_array(a.id)),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM assets a JOIN packs p ON p.id = a.pack_id
       WHERE p.status = 'ready' AND p.archived_at IS NULL AND a.archived_at IS NULL
         AND a.kind IN ('model', 'animation') AND json_type(a.meta, '$.dimensions') IS NULL
         AND json_extract(a.meta, '$.take_of') IS NULL
         AND a.ext IN ('stl', 'ply', 'vox', 'obj', 'fbx', '3ds', '3mf', 'usd', 'usda', 'usdc', 'usdz', 'gltf', 'glb',
                       'skp', 'dae', 'zae', 'off', 'vrm', 'x3d', 'x3dv', 'x3dz', 'wrl', 'wrz', 'splat', 'spz')
       GROUP BY a.pack_id;",
    // 115: a quicky link holds a one-use claim, not an access token. Claimed tokens expire after inactivity.
    "ALTER TABLE access_tokens ADD COLUMN idle_days INTEGER CHECK (idle_days BETWEEN 1 AND 365);
     CREATE TABLE token_claims (
       id INTEGER PRIMARY KEY,
       code_hash TEXT NOT NULL UNIQUE,
       name TEXT NOT NULL,
       role TEXT NOT NULL CHECK (role IN ('view', 'edit', 'admin')),
       created_by INTEGER NOT NULL REFERENCES users(id) ON DELETE CASCADE,
       created_at TEXT NOT NULL,
       expires_at INTEGER NOT NULL,
       idle_days INTEGER NOT NULL CHECK (idle_days BETWEEN 1 AND 365)
     );
     CREATE INDEX token_claims_owner ON token_claims(created_by);
     CREATE INDEX token_claims_expiry ON token_claims(expires_at);",
    // 116: a surface marked see-through (glTF's `BLEND`) that nothing on can be (a solid color, a texture with no
    // clear texel) is drawn solid, by the browser's viewer and the server alike: drawn see-through it hid nothing
    // behind it, so a box showed its own inside through its walls. A model's thumbnail a browser drew gives way to
    // the server's drawing, and a browser draws it again when it's next shown.
    "UPDATE assets SET thumb_source = NULL WHERE kind = 'model' AND thumb_source = 'browser';",
    // 117: what agents and people learned about an asset while using it (see `observations.rs`): a list that only
    // grows, each with its key, value, the scope it holds in (`''` for everywhere), and who wrote it and how. A
    // retracted one is kept, marked.
    "CREATE TABLE asset_observations (
       id           INTEGER PRIMARY KEY,
       asset_id     TEXT NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
       key          TEXT NOT NULL,
       value        TEXT NOT NULL,
       scope        TEXT NOT NULL DEFAULT '',
       note         TEXT,
       evidence     TEXT,
       who          TEXT,
       source       TEXT NOT NULL,
       at           TEXT NOT NULL,
       retracted_at TEXT,
       retracted_by TEXT
     );
     CREATE INDEX asset_observations_asset ON asset_observations(asset_id, key, scope);
     CREATE INDEX asset_observations_key ON asset_observations(key, scope) WHERE retracted_at IS NULL;",
    // 118: where a model stands and what can stand on it (see `api/placement.rs`), as worked out: `computed_as` is
    // the way it was (the version, the pack's facing and the model's front), `source_hash` the files it was read
    // from, so it's worked out again when either changes. Kept apart from `meta`, which a retag rewrites whole.
    "CREATE TABLE asset_placement (
       asset_id     TEXT PRIMARY KEY REFERENCES assets(id) ON DELETE CASCADE,
       computed_as  TEXT NOT NULL,
       source_hash  TEXT NOT NULL,
       json         TEXT NOT NULL,
       computed_at  TEXT NOT NULL
     );",
    // 119: the support surfaces of each model whose placement is worked out, as a search by surface reads them:
    // corrections that hold everywhere applied, surfaces said to hold nothing left out (see `api/placement.rs`).
    "CREATE TABLE asset_surfaces (
       asset_id    TEXT NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
       n           INTEGER NOT NULL,
       surface_id  TEXT NOT NULL,
       height_m    REAL NOT NULL,
       width_m     REAL NOT NULL,
       depth_m     REAL NOT NULL,
       area_m2     REAL NOT NULL,
       clear_m     REAL,
       source      TEXT NOT NULL,
       PRIMARY KEY (asset_id, n)
     );
     CREATE INDEX asset_surfaces_width ON asset_surfaces(width_m, depth_m);
     CREATE INDEX asset_surfaces_height ON asset_surfaces(height_m);",
    // 120: units, a named thing (a character, a soda can) and the assets that make it up, each in one role. An asset
    // can be in many units. A member whose asset is deleted (its pack read again, say) leaves a tombstone saying what
    // it was, by its file's bytes and path, so it can be found again; one a person takes out by hand leaves none.
    "CREATE TABLE units (
       id          TEXT PRIMARY KEY,
       name        TEXT NOT NULL UNIQUE COLLATE NOCASE,
       kind        TEXT,
       description TEXT,
       cover_id    TEXT REFERENCES assets(id) ON DELETE SET NULL,
       created_at  TEXT NOT NULL,
       updated_at  TEXT NOT NULL
     );
     CREATE INDEX units_cover ON units(cover_id) WHERE cover_id IS NOT NULL;
     CREATE TABLE unit_members (
       unit_id   TEXT NOT NULL REFERENCES units(id) ON DELETE CASCADE,
       asset_id  TEXT NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
       role      TEXT NOT NULL
                 CHECK (role IN ('main', 'look', 'rig', 'animation', 'part', 'skin', 'variant', 'sound', 'extra')),
       label     TEXT,
       who       TEXT,
       source    TEXT NOT NULL,
       suggested INTEGER NOT NULL DEFAULT 0,
       added_at  TEXT NOT NULL,
       PRIMARY KEY (unit_id, asset_id)
     ) WITHOUT ROWID;
     CREATE INDEX unit_members_asset ON unit_members(asset_id);
     CREATE UNIQUE INDEX unit_members_main ON unit_members(unit_id) WHERE role = 'main';
     CREATE TABLE unit_tombstones (
       unit_id   TEXT NOT NULL REFERENCES units(id) ON DELETE CASCADE,
       blob_hash TEXT NOT NULL,
       pack_id   TEXT NOT NULL,
       path      TEXT NOT NULL,
       role      TEXT NOT NULL,
       label     TEXT,
       gone_at   TEXT NOT NULL,
       PRIMARY KEY (unit_id, blob_hash, path)
     ) WITHOUT ROWID;
     CREATE INDEX unit_tombstones_gone ON unit_tombstones(gone_at);
     CREATE TRIGGER unit_members_tombstone BEFORE DELETE ON assets
       WHEN EXISTS (SELECT 1 FROM unit_members WHERE asset_id = old.id) BEGIN
       INSERT OR REPLACE INTO unit_tombstones (unit_id, blob_hash, pack_id, path, role, label, gone_at)
         SELECT m.unit_id, old.blob_hash, old.pack_id, old.path, m.role, m.label,
                strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
           FROM unit_members m WHERE m.asset_id = old.id;
     END;",
    // 121: how Unreal reads a texture (`texture`: whether it's sRGB, whether its green is turned over) is kept with what
    // it came from, and materials made of Unreal's textures are drawn by it: normal maps DirectX style, leaves cut out
    // as the Unreal materials using them say. Textures converted before are read again in the background, which reads
    // their settings from the packages still kept and redraws the materials that change.
    "ALTER TABLE asset_origin ADD COLUMN texture TEXT;
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'retag', a.pack_id, json_object('assets', json_group_array(a.id), 'then_llm', json('false')),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM asset_origin o JOIN assets a ON a.id = o.asset_id JOIN packs p ON p.id = a.pack_id
       WHERE p.status = 'ready' AND p.archived_at IS NULL AND a.archived_at IS NULL AND o.class = 'Texture2D'
       GROUP BY a.pack_id;",
    // 122: what an Unreal material's inputs are fed (`material`: its maps, and the numbers they're multiplied by) is kept
    // with what it came from, and the texture sets it uses are drawn by it: how rough, how shiny, what glows and what
    // light comes through. Materials converted before are read again in the background, from the packages still kept,
    // unless the step above has queued their pack already.
    "ALTER TABLE asset_origin ADD COLUMN material TEXT;
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'retag', a.pack_id, json_object('assets', json_group_array(a.id), 'then_llm', json('false')),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM asset_origin o JOIN assets a ON a.id = o.asset_id JOIN packs p ON p.id = a.pack_id
       WHERE p.status = 'ready' AND p.archived_at IS NULL AND a.archived_at IS NULL AND o.class = 'Material'
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = a.pack_id AND j.kind = 'retag' AND j.status = 'queued')
       GROUP BY a.pack_id;",
    // 123: songs, music that comes in several files (an intro and a loop, an instrumental, a minute's cut), as one asset
    // each (see `songs`). `song_parts` has what each file of one is and how far into the first it starts;
    // `song_suggestions`, files that may go with another by their names but don't sound it; `song_choices`, what people
    // said: the song a file is in by its key, or NULL for none; `song_matches`, recordings compared, by their hashes
    // (with no offset when one can't be heard). The packs there already are gone through in the background.
    "CREATE TABLE song_parts (
       asset_id    TEXT PRIMARY KEY REFERENCES assets(id) ON DELETE CASCADE,
       song_id     TEXT NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
       n           INTEGER NOT NULL,
       section     TEXT,
       number      INTEGER,
       version     TEXT,
       layer       TEXT,
       offset_secs REAL,
       by_hand     INTEGER NOT NULL DEFAULT 0
     ) WITHOUT ROWID;
     CREATE INDEX song_parts_song ON song_parts(song_id, n);
     CREATE TABLE song_suggestions (
       asset_id TEXT PRIMARY KEY REFERENCES assets(id) ON DELETE CASCADE,
       with_id  TEXT NOT NULL REFERENCES assets(id) ON DELETE CASCADE,
       part     TEXT NOT NULL
     ) WITHOUT ROWID;
     CREATE INDEX song_suggestions_with ON song_suggestions(with_id);
     CREATE TABLE song_choices (
       asset_id TEXT PRIMARY KEY REFERENCES assets(id) ON DELETE CASCADE,
       song_key TEXT,
       part     TEXT,
       who      TEXT,
       at       TEXT NOT NULL
     ) WITHOUT ROWID;
     CREATE TABLE song_matches (
       whole       TEXT NOT NULL,
       part        TEXT NOT NULL,
       version     INTEGER NOT NULL,
       offset_secs REAL,
       score       REAL,
       lift        REAL,
       PRIMARY KEY (whole, part)
     ) WITHOUT ROWID;
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'songs', a.pack_id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM assets a JOIN packs p ON p.id = a.pack_id
       WHERE p.status = 'ready' AND p.archived_at IS NULL AND a.archived_at IS NULL AND a.kind = 'audio'
       GROUP BY a.pack_id HAVING COUNT(*) > 1;",
    // 124: a WAV's description and artist were read past their end, into what Logic Pro's memory had there, which came out
    // as gibberish: characters no text has. Those descriptions go, and the sounds are read again in the background, then
    // the songs they stand for.
    "CREATE TEMP TABLE garbled AS
       SELECT a.id, a.pack_id, a.ext FROM assets a,
              (SELECT '*[' || char(1) || '-' || char(8) || char(14) || '-' || char(31) || char(127) || char(65533) || ']*'
                 AS junk)
        WHERE a.kind = 'audio'
          AND (a.source_description GLOB junk OR json_extract(a.meta, '$.artist') GLOB junk);
     UPDATE assets SET source_description = NULL WHERE id IN (SELECT id FROM garbled);
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT k.value, g.pack_id,
              CASE k.value WHEN 'songs' THEN '{}'
                ELSE json_object('assets', json_group_array(g.id ORDER BY g.id) FILTER (WHERE g.ext <> 'dynamicmusic'),
                                 'then_llm', json('false')) END,
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM json_each('[\"retag\",\"songs\"]') k, garbled g JOIN packs p ON p.id = g.pack_id
       WHERE p.status = 'ready' AND p.archived_at IS NULL
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = g.pack_id AND j.kind = k.value AND j.status = 'queued'
                            AND (k.value = 'songs' OR json_extract(j.payload, '$.assets') IS NULL))
       GROUP BY k.value, g.pack_id ORDER BY k.value;
     DROP TABLE garbled;",
    // 125: names in zips from Japanese Windows were read as CP437. Those that aren't plain ASCII are looked at once, at
    // start (see `zip_names`).
    "CREATE TABLE misread_names (asset_id TEXT PRIMARY KEY REFERENCES assets(id) ON DELETE CASCADE) WITHOUT ROWID;
     INSERT INTO misread_names SELECT id FROM assets WHERE path GLOB '*[^ -~]*';",
    // 126: models exported from Unreal wear the Unreal materials in their slots, and are drawn in them. Packs with some look
    // for materials again in the background, which works that out from the files Hoard has and redraws them, unless
    // they're about to anyway.
    "INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready' AND p.archived_at IS NULL
         AND EXISTS (SELECT 1 FROM assets a JOIN asset_origin o ON o.asset_id = a.id
                      WHERE a.pack_id = p.id AND a.kind = 'model' AND o.class IN ('StaticMesh', 'SkeletalMesh'))
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind IN ('materials', 'retag') AND j.pack_id = p.id
                           AND j.status = 'queued');",
    // 127: the program a WAV was made with (BWF's Originator, "Logic Pro X") was taken for its artist. WAVs with an artist
    // are read again in the background, then the songs they stand for.
    "INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT k.value, a.pack_id,
              CASE k.value WHEN 'songs' THEN '{}'
                ELSE json_object('assets', json_group_array(a.id ORDER BY a.id), 'then_llm', json('false')) END,
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM json_each('[\"retag\",\"songs\"]') k, assets a JOIN packs p ON p.id = a.pack_id
       WHERE p.status = 'ready' AND p.archived_at IS NULL AND a.ext IN ('wav', 'wave', 'bwf')
         AND json_extract(a.meta, '$.artist') IS NOT NULL
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = a.pack_id AND j.kind = k.value AND j.status = 'queued'
                            AND (k.value = 'songs' OR json_extract(j.payload, '$.assets') IS NULL))
       GROUP BY k.value, a.pack_id ORDER BY k.value;",
    // 128: a model file cut into pieces of its own is shown by them (see `db::SUPPORTING`), as a file of clips is by
    // its takes: what a piece is of is looked up as quickly as what a take is of. (Libraries that ran a build of this
    // before it was released have the index already.)
    "CREATE INDEX IF NOT EXISTS assets_piece_of ON assets (json_extract(meta, '$.piece_of'));",
    // 129: a song's `END` was played after its loop, though it's the whole piece once more, and long sound effects were
    // taken for songs. Packs with songs, or sounds that may be, are gone through again in the background.
    "INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'songs', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready' AND p.archived_at IS NULL
         AND p.id IN (SELECT a.pack_id FROM assets a WHERE a.id IN (SELECT song_id FROM song_parts
                                                                    UNION SELECT asset_id FROM song_suggestions))
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind = 'songs' AND j.pack_id = p.id AND j.status = 'queued');",
    // 130: albums that number their songs and the files of each (`MC01_05 - Rabbit`) had no songs found, and some sound effects
    // were still taken for them. Packs with music are gone through again in the background.
    "INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'songs', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready' AND p.archived_at IS NULL
         AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id AND a.kind = 'audio' AND a.category LIKE 'music%')
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = p.id AND j.kind = 'songs' AND j.status = 'queued');",
    // 131: Unreal materials made of layers (the UE4 mannequin's) are read, with the functions their layers come from and the
    // switches their instances set, and the models wearing them are drawn in their colors. Materials that couldn't be followed
    // all the way are read again in the background, from the packages still kept.
    "UPDATE asset_origin SET material = NULL
       WHERE class = 'Material' AND blob_hash IS NOT NULL AND (material IN ('false', '{}') OR material LIKE '%\"other\"%');
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready' AND p.archived_at IS NULL
         AND EXISTS (SELECT 1 FROM assets a JOIN asset_origin o ON o.asset_id = a.id WHERE a.pack_id = p.id
                      AND o.class IN ('Material', 'MaterialInstanceConstant') AND o.material IS NULL)
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind IN ('materials', 'retag') AND j.pack_id = p.id
                           AND j.status = 'queued');",
    // 132: whether a pack's license is for Unreal Engine only, as its store's file says (yes, likely, no, unknown), which ship
    // checks and credits warn about. Packs with a fab.json have it read again in the background.
    "ALTER TABLE pack_context ADD COLUMN unreal_only TEXT;
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'read_files', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready' AND p.archived_at IS NULL
         AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id AND a.ext = 'json'
                      AND (a.path = 'fab.json' OR a.path LIKE '%/fab.json'))
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind = 'read_files' AND j.pack_id = p.id AND j.status = 'queued');",
    // 133: Unreal materials that do everything, most of it switched off (Synty's M_GenericBase), are followed, with textures
    // given to their samplers and named reroutes. The models wearing them had no materials. Those that couldn't be followed all
    // the way are read again in the background, from the packages still kept.
    "UPDATE asset_origin SET material = NULL
       WHERE class = 'Material' AND blob_hash IS NOT NULL AND material LIKE '%\"other\"%';
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready' AND p.archived_at IS NULL
         AND EXISTS (SELECT 1 FROM assets a JOIN asset_origin o ON o.asset_id = a.id WHERE a.pack_id = p.id
                      AND o.class IN ('Material', 'MaterialInstanceConstant') AND o.material IS NULL)
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind IN ('materials', 'retag') AND j.pack_id = p.id
                           AND j.status = 'queued');",
    // 134: in packs of over 1000 packages, Unreal Editor got animations without a mesh to export them with. Those that failed are
    // tried again.
    "UPDATE unreal_status SET status = 'needs_editor', reason = 'tried again, with a mesh that uses its skeleton',
            updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       WHERE status = 'failed' AND class = 'AnimSequence';",
    // 135: how many of each pack's assets were converted (Unreal packages and conversion rules), kept as conversions
    // come and go: every pack shown, even one looked up to see it exists, counted every conversion in the library,
    // 23 seconds with 165,000 of them.
    "CREATE TABLE pack_converted (pack_id TEXT PRIMARY KEY, n INTEGER NOT NULL) WITHOUT ROWID;
     INSERT INTO pack_converted (pack_id, n)
       SELECT a.pack_id, COUNT(*) FROM asset_origin o JOIN assets a ON a.id = o.asset_id GROUP BY a.pack_id;
     CREATE TRIGGER pack_converted_added AFTER INSERT ON asset_origin BEGIN
         INSERT INTO pack_converted (pack_id, n) SELECT pack_id, 1 FROM assets WHERE id = new.asset_id
           ON CONFLICT (pack_id) DO UPDATE SET n = n + 1;
     END;
     -- Counted off here, while the asset is still there to say which pack: deleting it takes its conversion with it.
     CREATE TRIGGER pack_converted_asset_gone BEFORE DELETE ON assets
       WHEN EXISTS (SELECT 1 FROM asset_origin WHERE asset_id = old.id) BEGIN
         UPDATE pack_converted SET n = n - 1 WHERE pack_id = old.pack_id;
     END;
     -- A conversion forgotten while its asset stays; one going with its asset was counted off above.
     CREATE TRIGGER pack_converted_gone AFTER DELETE ON asset_origin BEGIN
         UPDATE pack_converted SET n = n - 1 WHERE pack_id = (SELECT pack_id FROM assets WHERE id = old.asset_id);
     END;
     CREATE TRIGGER pack_converted_moved AFTER UPDATE OF pack_id ON assets
       WHEN old.pack_id IS NOT new.pack_id AND EXISTS (SELECT 1 FROM asset_origin WHERE asset_id = new.id) BEGIN
         UPDATE pack_converted SET n = n - 1 WHERE pack_id = old.pack_id;
         INSERT INTO pack_converted (pack_id, n) VALUES (new.pack_id, 1) ON CONFLICT (pack_id) DO UPDATE SET n = n + 1;
     END;",
    // 136: indexes that hold all a frequent look through the library needs, so it doesn't fetch each asset or file:
    // what's left for looks, image and sound search to do (by kind and extension, with the thumbnail and file), which
    // sounds no file uses any more (by file, with its kind), the size of each file, and a pack's jobs.
    "CREATE INDEX assets_kind_media ON assets (kind, ext, thumb_hash, blob_hash);
     DROP INDEX assets_blob;
     CREATE INDEX assets_blob ON assets (blob_hash, kind);
     CREATE INDEX blobs_hash_size ON blobs (hash, size);
     CREATE INDEX jobs_pack ON jobs (pack_id, status);",
    // 137: a material nobody knows is drawn in a checker, not plain (`hoard_render::UNKNOWN`, `stand_in`). Packs with
    // models Unreal exported, or with a stand-in's name among their materials, look for materials again, which finds
    // the slots it couldn't fill (`unknown_slots`), draws those models again and tags them `material:unknown`; models
    // the server drew undressed, with no material found for them and either a stand-in's name among their materials
    // or none read, are drawn again.
    "INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready' AND p.archived_at IS NULL
        AND (EXISTS (SELECT 1 FROM assets a JOIN asset_links l ON l.from_id = a.id AND l.rel = 'material'
                       JOIN asset_origin o ON o.asset_id = l.to_id
                      WHERE a.pack_id = p.id AND a.kind = 'model'
                        AND json_array_length(a.meta, '$.material_names') > 0)
             OR EXISTS (SELECT 1 FROM assets a, json_each(a.meta, '$.material_names') n
                         WHERE a.pack_id = p.id AND a.kind = 'model'
                           AND (lower(n.value) LIKE 'worldgridmaterial%' OR lower(n.value) LIKE 'default%'
                                OR lower(n.value) LIKE 'fbx default material%' OR lower(n.value) LIKE 'lambert%'
                                OR lower(n.value) LIKE 'initialshadinggroup%' OR lower(n.value) LIKE 'no name%'
                                OR lower(n.value) LIKE 'none%')))
        AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind = 'materials' AND j.pack_id = p.id
                          AND j.status IN ('queued', 'running'));
     UPDATE assets SET thumb_drawn = 0
      WHERE kind = 'model' AND thumb_source IS NULL AND thumb_hash IS NOT NULL AND archived_at IS NULL
        AND json_extract(meta, '$.thumb_dressed') IS NULL
        AND NOT EXISTS (SELECT 1 FROM asset_links l WHERE l.from_id = assets.id
                          AND l.rel IN ('material', 'texture', 'guess'))
        AND (json_extract(meta, '$.material_names') IS NULL
             OR EXISTS (SELECT 1 FROM json_each(meta, '$.material_names') n
                         WHERE lower(n.value) LIKE 'worldgridmaterial%' OR lower(n.value) LIKE 'default%'
                            OR lower(n.value) LIKE 'fbx default material%' OR lower(n.value) LIKE 'lambert%'
                            OR lower(n.value) LIKE 'initialshadinggroup%' OR lower(n.value) LIKE 'no name%'
                            OR lower(n.value) LIKE 'none%'));",
    // 138: a Unity model whose file names one material nobody made (`IconSHD`, left from the artist's scene) wears the one
    // the pack's prefabs draw it with (`materials::prefabs`). Packs with prefabs and Unity materials look again.
    "INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready' AND p.archived_at IS NULL
        AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id AND a.ext = 'prefab')
        AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id AND a.ext = 'mat')
        AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind = 'materials' AND j.pack_id = p.id
                          AND j.status IN ('queued', 'running'));",
    // 139: models by their triangles, for a model's near copies (`nearcopies::of_asset`): read from every model's
    // metadata, they took a model's page most of a second to open.
    "CREATE INDEX IF NOT EXISTS assets_triangles ON assets (json_extract(meta, '$.triangles')) WHERE kind = 'model';",
    // 140: a model a browser drew missing textures (`browser-partial`) is drawn again wearing the materials found
    // since (`materials::models::dress_models`): POLYGON Icons' peach, drawn white in a browser before its prefabs
    // were read, kept that thumbnail.
    "INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready' AND p.archived_at IS NULL
        AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id AND a.kind = 'model'
                      AND a.thumb_source = 'browser-partial'
                      AND EXISTS (SELECT 1 FROM asset_links l WHERE l.from_id = a.id AND l.rel IN ('material', 'texture')))
        AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind = 'materials' AND j.pack_id = p.id
                          AND j.status IN ('queued', 'running'));",
    // 141: a Unity model wears its materials as they are, cut out or see-through (`materials::models::wear`), not
    // their color maps alone: foliage drawn as black cards is drawn again.
    "UPDATE assets SET meta = json_remove(meta, '$.thumb_dressed')
      WHERE kind = 'model' AND json_type(meta, '$.material_slots') IS NOT NULL
        AND json_type(meta, '$.slot_looks') IS NULL
        AND EXISTS (SELECT 1 FROM json_each(assets.meta, '$.material_slots') s JOIN assets m ON m.id = s.value
                     WHERE json_extract(m.meta, '$.look.alpha_mode') IS NOT NULL);
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready' AND p.archived_at IS NULL
        AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id AND a.kind = 'model'
                      AND json_type(a.meta, '$.material_slots') IS NOT NULL AND json_type(a.meta, '$.slot_looks') IS NULL
                      AND json_type(a.meta, '$.thumb_dressed') IS NULL AND a.thumb_hash IS NOT NULL)
        AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind = 'materials' AND j.pack_id = p.id
                          AND j.status IN ('queued', 'running'));",
    // 142: a Unity material's textures are also read by their properties' names where its shader is the pack's own
    // (`_Base_Color_Texture`: `crate::materials::role_of_property`), and a model is dressed in a TGA map itself, not
    // its thumbnail, scaled weighted by opacity (thin cut-out grass had come out nearly black). Models in a pack with
    // Unity materials whose slots wear a material without maps, or a see-through TGA, are dressed again after the
    // pack's materials are read again.
    "UPDATE assets SET meta = json_remove(meta, '$.thumb_dressed')
      WHERE kind = 'model' AND json_type(meta, '$.thumb_dressed') IS NOT NULL
        AND pack_id IN (SELECT pack_id FROM assets WHERE ext = 'mat')
        AND EXISTS (SELECT 1 FROM json_each(assets.meta, '$.material_slots') s
                     WHERE NOT EXISTS (SELECT 1 FROM material_maps m WHERE m.material_id = s.value)
                        OR EXISTS (SELECT 1 FROM material_maps m JOIN assets t ON t.id = m.texture_id
                                    WHERE m.material_id = s.value AND lower(t.ext) = 'tga'
                                      AND json_extract(t.meta, '$.alpha') = 1));
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready' AND p.archived_at IS NULL
        AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id AND a.ext = 'mat')
        AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind = 'materials' AND j.pack_id = p.id
                          AND j.status IN ('queued', 'running'));",
    // 143: the renderer lights the side of a triangle the camera sees, whichever way its corners run (hair cards wound
    // either way had half their faces lit from behind, flat gray), and never takes a slot the server dressed for an
    // exporter's stand-in by its name (a Unity model's slot `default` in a plain gray material was drawn as a
    // checker). Models dressed in a pack with Unity materials, and those with a slot so named, are dressed again.
    "UPDATE assets SET meta = json_remove(meta, '$.thumb_dressed')
      WHERE kind = 'model' AND json_type(meta, '$.thumb_dressed') IS NOT NULL
        AND (pack_id IN (SELECT pack_id FROM assets WHERE ext = 'mat')
             OR EXISTS (SELECT 1 FROM json_each(assets.meta, '$.material_slots') s
                         WHERE rtrim(rtrim(lower(trim(s.key)), '0123456789'), '_ .#') IN
                               ('worldgridmaterial', 'defaultmaterial', 'default material', 'default',
                                'fbx default material', 'lambert', 'initialshadinggroup', 'no name', 'none')));
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready' AND p.archived_at IS NULL
        AND (EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id AND a.ext = 'mat')
             OR EXISTS (SELECT 1 FROM assets a, json_each(a.meta, '$.material_slots') s
                         WHERE a.pack_id = p.id AND a.kind = 'model'
                           AND rtrim(rtrim(lower(trim(s.key)), '0123456789'), '_ .#') IN
                               ('worldgridmaterial', 'defaultmaterial', 'default material', 'default',
                                'fbx default material', 'lambert', 'initialshadinggroup', 'no name', 'none')))
        AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind = 'materials' AND j.pack_id = p.id
                          AND j.status IN ('queued', 'running'));",
    // 144: see-through pictures' thumbnails are drawn again, weighted by opacity (`crate::see_through`): one light
    // background job a pack that has any.
    "INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'redraw_see_through', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready' AND p.archived_at IS NULL
        AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id AND a.kind = 'texture'
                      AND json_extract(a.meta, '$.alpha') = 1 AND a.thumb_source IS NULL);",
    // 145: a Unity material none of whose textures is named as its color is read by its Shader Graph's wiring
    // (`materials::shader_graph`): those with a graph in their pack are found again, and the models drawn plain for
    // want of one dressed again.
    "UPDATE assets SET meta = json_remove(meta, '$.thumb_dressed')
      WHERE kind = 'model' AND json_type(meta, '$.thumb_dressed') IS NOT NULL
        AND pack_id IN (SELECT pack_id FROM assets WHERE ext = 'shadergraph')
        AND EXISTS (SELECT 1 FROM json_each(assets.meta, '$.material_slots') s
                     WHERE NOT EXISTS (SELECT 1 FROM material_maps m
                                        WHERE m.material_id = s.value AND m.role = 'base_color'));
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready' AND p.archived_at IS NULL
        AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id AND a.ext = 'shadergraph')
        AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind = 'materials' AND j.pack_id = p.id
                          AND j.status IN ('queued', 'running'));",
    // 146: an Unreal material whose Base Color is mixed in a way that can be painted is painted, not drawn as one of the
    // sets it samples (the Stone Golem's dark stone was drawn as its pale color map): packs with a material whose Base
    // Color is more than one texture have their materials found again. Only models whose slots then wear something
    // else are drawn again (`link_unreal_slots`).
    "CREATE TEMP TABLE mixed_unreal AS
       SELECT DISTINCT a.pack_id FROM asset_origin o JOIN assets a ON a.id = o.asset_id
        WHERE o.class = 'Material'
          AND (json_extract(o.material, '$.BaseColor') LIKE '%\"lerp\"%'
               OR json_extract(o.material, '$.BaseColor') LIKE '%\"multiply\"%'
               OR json_extract(o.material, '$.BaseColor') LIKE '%\"add\"%');
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready' AND p.archived_at IS NULL AND p.id IN (SELECT pack_id FROM mixed_unreal)
        AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind = 'materials' AND j.pack_id = p.id
                          AND j.status IN ('queued', 'running'));
     DROP TABLE mixed_unreal;",
    // 147: an Unreal material painted from its wiring takes its occlusion only from a map: one number all over (Synty's
    // is 0) darkened all of the room's light, where Unreal's dims only the sky's. Packs with painted Unreal materials
    // are painted again; the models wearing what changed are drawn again.
    "INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready' AND p.archived_at IS NULL
        AND EXISTS (SELECT 1 FROM assets a JOIN derivatives d ON d.asset_id = a.id AND d.kind LIKE 'painted-%'
                     WHERE a.pack_id = p.id)
        AND EXISTS (SELECT 1 FROM asset_origin o JOIN assets a ON a.id = o.asset_id
                     WHERE a.pack_id = p.id AND o.class = 'Material')
        AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind = 'materials' AND j.pack_id = p.id
                          AND j.status IN ('queued', 'running'));",
    // 148: a model's import options (Kiwicat's `crate.glb.import`, linked as `options`) support it, as a glTF's buffers
    // do: the triggers keeping `assets.supports` know them. None were kept before, so nothing is worked out again.
    concat!(
        "DROP TRIGGER asset_links_added;
         DROP TRIGGER asset_links_gone;
         DROP TRIGGER asset_links_changed;
         DROP TRIGGER material_maps_added;
         DROP TRIGGER material_maps_gone;
         DROP TRIGGER material_maps_changed;
         DROP TRIGGER assets_supports_kind;
         CREATE TRIGGER asset_links_added AFTER INSERT ON asset_links BEGIN
             UPDATE assets SET supports = ",
        needed_148!(),
        " WHERE id = new.to_id;
         END;
         CREATE TRIGGER asset_links_gone AFTER DELETE ON asset_links BEGIN
             UPDATE assets SET supports = ",
        needed_148!(),
        " WHERE id = old.to_id;
         END;
         CREATE TRIGGER asset_links_changed AFTER UPDATE ON asset_links BEGIN
             UPDATE assets SET supports = ",
        needed_148!(),
        " WHERE id IN (old.to_id, new.to_id);
         END;
         CREATE TRIGGER material_maps_added AFTER INSERT ON material_maps BEGIN
             UPDATE assets SET supports = ",
        needed_148!(),
        " WHERE id = new.texture_id;
         END;
         CREATE TRIGGER material_maps_gone AFTER DELETE ON material_maps BEGIN
             UPDATE assets SET supports = ",
        needed_148!(),
        " WHERE id = old.texture_id;
         END;
         CREATE TRIGGER material_maps_changed AFTER UPDATE ON material_maps BEGIN
             UPDATE assets SET supports = ",
        needed_148!(),
        " WHERE id IN (old.texture_id, new.texture_id);
         END;
         CREATE TRIGGER assets_supports_kind AFTER UPDATE OF kind, ext ON assets
           WHEN old.kind IS NOT new.kind OR old.ext IS NOT new.ext BEGIN
             UPDATE assets SET supports = ",
        needed_148!(),
        " WHERE id = new.id OR id IN (SELECT to_id FROM asset_links WHERE from_id = new.id AND rel = 'texture');
         END;"
    ),
    // 149: a map was shrunk weighted by its alpha whatever the alpha was for, so where it was wholly clear its color came
    // out black: a metal map's or a color map's smoothness kept in its alpha, 0 where it's rough, made the metal and the
    // color there black (`materials::shrink`). See-through pictures' thumbnails are drawn again (`crate::see_through`),
    // and models dressed in a map with see-through pixels are dressed again. And models tagged `material:unknown` by a
    // stand-in's name alone are looked at again.
    "UPDATE assets SET meta = json_remove(meta, '$.thumb_weighted')
      WHERE kind = 'texture' AND json_type(meta, '$.thumb_weighted') IS NOT NULL;
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'redraw_see_through', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready' AND p.archived_at IS NULL
        AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id AND a.kind = 'texture'
                      AND json_extract(a.meta, '$.alpha') = 1 AND a.thumb_source IS NULL)
        AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind = 'redraw_see_through' AND j.pack_id = p.id
                          AND j.status IN ('queued', 'running'));
     UPDATE assets SET meta = json_remove(meta, '$.thumb_dressed')
      WHERE kind = 'model' AND json_type(meta, '$.thumb_dressed') IS NOT NULL
        AND EXISTS (SELECT 1 FROM json_each(assets.meta, '$.material_slots') s
                      JOIN material_maps m ON m.material_id = s.value JOIN assets t ON t.id = m.texture_id
                     WHERE json_extract(t.meta, '$.alpha') = 1);
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready' AND p.archived_at IS NULL
        AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id AND a.kind = 'model'
                      AND json_type(a.meta, '$.material_slots') IS NOT NULL
                      AND json_type(a.meta, '$.thumb_dressed') IS NULL AND a.thumb_hash IS NOT NULL)
        AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind = 'materials' AND j.pack_id = p.id
                          AND j.status IN ('queued', 'running'));
     -- And `material:unknown` is only for models drawn in a checker: one with textures linked to it, whatever its slots
     -- are named, wears them (`tagger::unknown_material`). Packs with a model so tagged look again.
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready' AND p.archived_at IS NULL
        AND EXISTS (SELECT 1 FROM assets a JOIN asset_tags t ON t.asset_id = a.id
                     WHERE a.pack_id = p.id AND t.tag = 'material:unknown')
        AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind = 'materials' AND j.pack_id = p.id
                          AND j.status IN ('queued', 'running'));",
    // 150: a take copied out every buffer view its clip read whole, and a reader keeping every clip's keys in one view
    // made each take carry the whole file (a file of 197 takes, 197 copies of it). Takes now copy out only their own
    // clip's bytes (`meshes::own_bytes`): every take made before is made again when the server next starts (see
    // `takes::backfill`), and the copies it no longer needs are let go.
    "UPDATE assets SET meta = json_set(meta, '$.take_from', '') WHERE json_extract(meta, '$.take_of') IS NOT NULL;",
    // 151: a leaf's color through the engine's `SpeedTreeColorVariation`, which no pack has, is the color it's given (a
    // Cartoon Valley tree's leaves were drawn white), and a painted material lets light through by its Subsurface Color
    // (a champagne bottle's wine). Packs with Unreal materials that use either are read again.
    "INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready' AND p.archived_at IS NULL
        AND EXISTS (SELECT 1 FROM asset_origin o JOIN assets a ON a.id = o.asset_id
                     WHERE a.pack_id = p.id AND o.class = 'Material'
                       AND (o.material LIKE '%SpeedTreeColorVariation%'
                            OR (json_type(o.material, '$.SubsurfaceColor') IS NOT NULL
                                AND EXISTS (SELECT 1 FROM assets x JOIN derivatives d ON d.asset_id = x.id
                                             WHERE x.pack_id = p.id AND d.kind LIKE 'painted-%'))))
        AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind = 'materials' AND j.pack_id = p.id
                          AND j.status IN ('queued', 'running'));",
    // 152: Unreal's Two-Sided Foliage lets light through by its Subsurface Color, as its Subsurface model does, and one
    // that's a texture is that texture's average color (Sunset's oak leaves are dark where lit, and green from the light
    // through them). Which materials use the model is only in their files, so packs with Unreal materials are read
    // again; only models whose looks change are drawn again.
    "INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready' AND p.archived_at IS NULL
        AND EXISTS (SELECT 1 FROM asset_origin o JOIN assets a ON a.id = o.asset_id
                     WHERE a.pack_id = p.id AND o.class = 'Material')
        AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind = 'materials' AND j.pack_id = p.id
                          AND j.status IN ('queued', 'running'));",
    // 153: a Two-Sided Foliage leaf lets a quarter of its Subsurface Color through, and none with nothing wired there:
    // at full strength, and with Unreal's default of white, Synty's leaves and sails were washed out where Unreal's
    // thumbnails show no glow. Packs whose models were given light through in 152 are read again.
    "INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready' AND p.archived_at IS NULL
        AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id AND a.kind = 'model'
                     AND json_extract(a.meta, '$.slot_looks') LIKE '%\"subsurface\"%')
        AND EXISTS (SELECT 1 FROM asset_origin o JOIN assets a ON a.id = o.asset_id
                     WHERE a.pack_id = p.id AND o.class = 'Material')
        AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind = 'materials' AND j.pack_id = p.id
                          AND j.status IN ('queued', 'running'));",
    // 154: a masked Unreal material is cut out by the texture wired to its Opacity Mask (the ivy's leaves, the Isometric
    // trees' alpha map), which joins its set as the opacity map: the leaves were solid cards. Packs with a material
    // wired so are read again.
    "INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready' AND p.archived_at IS NULL
        AND EXISTS (SELECT 1 FROM asset_origin o JOIN assets a ON a.id = o.asset_id
                     WHERE a.pack_id = p.id AND o.class = 'Material'
                       AND json_extract(o.material, '$.OpacityMask') LIKE '%\"texture\"%')
        AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind = 'materials' AND j.pack_id = p.id
                          AND j.status IN ('queued', 'running'));",
    // 155: a map that isn't a color map is scaled down as it is, not weighed by its alpha: an opacity map with alpha 0
    // all over (the Underwater canes' `T_Cane_A`) came out black, cutting the whole model away. Models wearing an
    // opacity map are drawn again.
    "UPDATE assets SET meta = json_set(json_remove(meta, '$.thumb_dressed'), '$.redress', 1)
      WHERE kind = 'model' AND json_type(meta, '$.thumb_dressed') IS NOT NULL
        AND EXISTS (SELECT 1 FROM json_each(assets.meta, '$.material_slots') s
                      JOIN material_maps m ON m.material_id = s.value AND m.role = 'opacity');
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready' AND p.archived_at IS NULL
        AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id AND a.kind = 'model'
                     AND json_extract(a.meta, '$.redress') = 1)
        AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind = 'materials' AND j.pack_id = p.id
                          AND j.status IN ('queued', 'running'));",
    // 156: 149 drew models and materials again before the see-through maps they wear, whose thumbnails were still the old
    // ones, black where clear (an oil bottle came out black). A pack's materials now wait for its pictures
    // (`db::jobs::CLAIM`): those wearing such a map are drawn once more.
    "UPDATE assets SET meta = json_remove(meta, '$.thumb_dressed')
      WHERE kind = 'model' AND json_type(meta, '$.thumb_dressed') IS NOT NULL
        AND (EXISTS (SELECT 1 FROM json_each(assets.meta, '$.material_slots') s
                       JOIN material_maps m ON m.material_id = s.value JOIN assets t ON t.id = m.texture_id
                      WHERE json_extract(t.meta, '$.alpha') = 1)
             OR EXISTS (SELECT 1 FROM asset_links l JOIN material_maps m ON m.material_id = l.to_id
                          JOIN assets t ON t.id = m.texture_id
                         WHERE l.from_id = assets.id AND l.rel = 'material' AND json_extract(t.meta, '$.alpha') = 1)
             OR EXISTS (SELECT 1 FROM asset_links l JOIN assets t ON t.id = l.to_id AND t.kind = 'texture'
                         WHERE l.from_id = assets.id AND json_extract(t.meta, '$.alpha') = 1));
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready' AND p.archived_at IS NULL
        AND EXISTS (SELECT 1 FROM assets t JOIN material_maps m ON m.texture_id = t.id
                     WHERE t.pack_id = p.id AND t.kind = 'texture' AND json_extract(t.meta, '$.alpha') = 1)
        AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind = 'materials' AND j.pack_id = p.id
                          AND j.status IN ('queued', 'running'));",
    // 157: a USD model in a folder with brackets in its name is read (`meshes::Unbracketed`): the `.usdz` of a Fab
    // download (`Neko Cat [69bcb07a]`) was looked for at what comes before them. Packs with a USD file that couldn't be
    // opened are analyzed again.
    "UPDATE packs SET status = 'ingesting'
       WHERE status = 'ready' AND archived_at IS NULL
         AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = packs.id
                     AND a.ext IN ('usd', 'usda', 'usdc', 'usdz')
                     AND json_extract(a.meta, '$.analysis_error') LIKE '%opening the USD stage%')
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = packs.id AND j.status IN ('queued', 'running'));
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'retag', p.id, '{\"then_llm\":false}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ingesting'
         AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id
                     AND a.ext IN ('usd', 'usda', 'usdc', 'usdz')
                     AND json_extract(a.meta, '$.analysis_error') LIKE '%opening the USD stage%')
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = p.id AND j.status IN ('queued', 'running'));",
    // 158: a model whose color is all in its glow (an unlit look, as converters to USD write one) is drawn glowing, where
    // it came out solid black (`bake::glow_alone`). Nothing kept says which are: those not wearing a pack's materials
    // whose thumbnail is all black and dark gray (its palette, see `looks::encode_palette`) are drawn again.
    "UPDATE assets SET thumb_drawn = 0
      WHERE kind = 'model' AND ext <> 'blend' AND thumb_source IS NULL AND archived_at IS NULL
        AND json_type(meta, '$.thumb_dressed') IS NULL
        AND thumb_hash IN (SELECT thumb_hash FROM looks
                            WHERE hex(palette) GLOB '[0-4]?0000??' OR hex(palette) GLOB '[0-4]?0000??[0-4]?0000??');",
    // 159: an Unreal animation that moves bones its skeleton no longer has is exported without them, where errors logged
    // as it loaded made it fail (`tools/unreal_export.py`). Those that failed are tried again, but for any that name no
    // skeleton, which can't be exported.
    "UPDATE unreal_status SET status = 'needs_editor', reason = 'tried again, with errors as it loads passed over',
            updated_at = strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       WHERE status = 'failed' AND class = 'AnimSequence'
         AND EXISTS (SELECT 1 FROM assets a WHERE a.id = unreal_status.asset_id
                      AND COALESCE(json_extract(a.meta, '$.ue_tags.Skeleton'), 'None') <> 'None');",
    // 160: big Unreal materials are followed further, what's on by default first, and one that still can't be followed
    // wears the set it samples as much of as any other but sets more of itself: the Retro Eighties props were drawn in a
    // checker, their material's dust effect, which is off, having used up all that was followed. The biggest are read
    // again from the packages still kept, and packs with a model whose material wasn't worked out are gone through again.
    "UPDATE asset_origin SET material = NULL
       WHERE class = 'Material' AND length(material) > 30000
         AND EXISTS (SELECT 1 FROM blobs b WHERE b.hash = asset_origin.blob_hash);
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready' AND p.archived_at IS NULL
         AND (EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id AND a.kind = 'model'
                       AND json_type(a.meta, '$.unknown_slots') IS NOT NULL)
              OR EXISTS (SELECT 1 FROM assets a JOIN asset_origin o ON o.asset_id = a.id WHERE a.pack_id = p.id
                          AND o.class = 'Material' AND o.material IS NULL))
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind IN ('materials', 'retag') AND j.pack_id = p.id
                           AND j.status = 'queued');",
    // 161: a model's material with no texture wears the pack's textures of its name (the Furry Girl's `Hair`, beside
    // `Hair.png`). Packs with textures and models not from Unreal are gone through again.
    "INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready' AND p.archived_at IS NULL
         AND EXISTS (SELECT 1 FROM assets t WHERE t.pack_id = p.id AND t.kind = 'texture')
         AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id AND a.kind = 'model'
                      AND a.ext IN ('fbx', 'obj', '3ds', 'glb')
                      AND NOT EXISTS (SELECT 1 FROM asset_origin o WHERE o.asset_id = a.id AND o.ext = 'uasset'))
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind IN ('materials', 'retag') AND j.pack_id = p.id
                           AND j.status = 'queued');",
    // 162: the assets that couldn't be read or drawn, which every start looks for (`issues::what_ran_out`). Found by
    // going through every asset's meta, it took 25 s on a library of 612,000 before the server took requests.
    "CREATE INDEX assets_errored ON assets(pack_id)
       WHERE json_extract(meta, '$.analysis_error') IS NOT NULL OR json_extract(meta, '$.thumb_error') IS NOT NULL;",
    // 163: what the looks, image search and sound search jobs have still to do, and have left over, found from indexes
    // of the keys alone. Every few seconds while the library had nothing to do, those questions went through the
    // tables' rows themselves (each with its vector or picture): 2 to 5 s a time on a library of 300,000 thumbnails.
    // A look from before prints (72) is done again by its version, which is now all that says it's done.
    "CREATE INDEX embeddings_model ON embeddings(model, thumb_hash);
     CREATE INDEX sound_embeddings_model ON sound_embeddings(model, hash);
     CREATE INDEX looks_version ON looks(thumb_hash, version);
     UPDATE looks SET version = -1 WHERE print IS NULL;",
    // 164: the thumbnails made otherwise than thumbnails are made now (`thumbs::stale`), asked at each start, found from
    // an index of how each was made rather than every asset's row: 1 s warm, much longer cold.
    "CREATE INDEX assets_thumb_state ON assets(thumb_px, thumb_q, thumb_drawn, kind)
       WHERE thumb_hash IS NOT NULL AND thumb_source IS NULL AND archived_at IS NULL;",
    // 165: GPU textures and cursors are read by pixelsmelt (`textures::smelt`), and look different: HDR ones (BC6H) were
    // nearly black, BC4 was red where it's gray, BC1's see-through pixels were black, and a cursor could show a smaller
    // picture than its best. Some that couldn't be read now are. Each is analyzed again, and what was made from one is
    // made again when next asked for.
    "DELETE FROM derivatives WHERE (kind = 'lite' OR kind LIKE 'as:%')
       AND asset_id IN (SELECT id FROM assets WHERE ext IN ('dds', 'ktx', 'ktx2', 'pvr', 'vtf', 'cur'));
     INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'retag', p.id, json_object('assets', json_group_array(a.id), 'then_llm', json('false')),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p JOIN assets a ON a.pack_id = p.id
      WHERE p.status = 'ready' AND p.archived_at IS NULL AND a.archived_at IS NULL
        AND a.ext IN ('dds', 'ktx', 'ktx2', 'pvr', 'vtf', 'cur')
        AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind = 'retag' AND j.pack_id = p.id AND j.status = 'queued')
      GROUP BY p.id;",
    // 166: a plain material that a model wears painted through its vertex colors (glTF's `COLOR_0`) isn't bare: the
    // paint is its look, and no texture is guessed for it by name. Models with bare materials have them read again, and
    // their packs are gone through again.
    "INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at)
       SELECT 'materials', p.id, '{}', strftime('%Y-%m-%dT%H:%M:%SZ', 'now'), strftime('%Y-%m-%dT%H:%M:%SZ', 'now'),
              strftime('%Y-%m-%dT%H:%M:%SZ', 'now')
       FROM packs p WHERE p.status = 'ready' AND p.archived_at IS NULL
         AND EXISTS (SELECT 1 FROM assets a WHERE a.pack_id = p.id AND a.kind = 'model'
                      AND json_array_length(a.meta, '$.bare_slots') > 0)
         AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind IN ('materials', 'retag') AND j.pack_id = p.id
                           AND j.status = 'queued');
     UPDATE assets SET meta = json_remove(meta, '$.bare_slots')
       WHERE kind = 'model' AND json_array_length(meta, '$.bare_slots') > 0;",
];
