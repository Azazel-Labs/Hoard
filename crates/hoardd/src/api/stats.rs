//! The library's numbers, and what it has been doing.

use std::time::Duration;

use crate::error::ApiResult;
use crate::{AppState, db, jobs};
use axum::Json;
use axum::extract::State;
use hoard_core::Stats;
use rusqlite::Connection;
use serde_json::{Value, json};

/// What takes the space: these read every file the library has (most of a second, on a big one), so they're kept
/// and made again in the background once it changes. The counts are always current.
#[derive(serde::Serialize, serde::Deserialize)]
struct Sizes {
    stored_bytes: u64,
    logical_bytes: u64,
    duplicate_assets: u64,
    preview_bytes: u64,
    conversion_cache_bytes: u64,
}

/// Made again at most every two minutes: while a library is importing, every write changes it, and making it again
/// after each look at the stats kept reading the whole library over and over.
static SIZES: db::Kept<Sizes> = db::Kept::new("the library's sizes", "library-sizes", sizes, Duration::from_mins(2));

fn sizes(c: &Connection) -> anyhow::Result<Sizes> {
    let one = |sql: &str| -> anyhow::Result<u64> { Ok(c.query_row(sql, [], |r| r.get::<_, i64>(0))? as u64) };
    Ok(Sizes {
        stored_bytes: one("SELECT COALESCE(SUM(size), 0) FROM blobs")?,
        // Kept per pack and kind as assets come and go (`pack_kinds`): adding up every asset's file took seconds.
        logical_bytes: one("SELECT COALESCE(SUM(bytes), 0) FROM pack_kinds")?,
        duplicate_assets: one(
            "SELECT COALESCE(SUM(n - 1), 0) FROM (SELECT COUNT(*) AS n FROM assets GROUP BY blob_hash HAVING n > 1)",
        )?,
        // The sizes from the index beside the hashes, not the blobs' rows: 1.9 s down to 0.4.
        preview_bytes: one("SELECT COALESCE(SUM(size), 0) FROM blobs INDEXED BY blobs_hash_size WHERE hash IN (
               SELECT thumb_hash FROM assets WHERE thumb_hash IS NOT NULL
               UNION SELECT blob_hash FROM derivatives WHERE kind IN ('views', 'preview', 'motion'))")?,
        conversion_cache_bytes: crate::formats::conversion_cache_bytes(c)?,
    })
}

/// How many assets of each kind the library has, most first; the archive has its own counts. From those kept per pack
/// (`pack_kinds`), less the few assets archived on their own: counting every asset took seconds, on each look at the
/// stats. (Those from their index: left to itself, SQLite went through every asset in kind order for them, a second.)
fn kind_counts(c: &Connection) -> anyhow::Result<Vec<hoard_core::Facet>> {
    let mut stmt = c.prepare_cached(
        "SELECT kind, SUM(n) FROM (
             SELECT k.kind, k.assets AS n FROM pack_kinds k JOIN packs p ON p.id = k.pack_id
              WHERE p.archived_at IS NULL
             UNION ALL
             SELECT a.kind, -COUNT(*) FROM assets a INDEXED BY assets_archived JOIN packs p ON p.id = a.pack_id
              WHERE a.archived_at IS NOT NULL AND p.archived_at IS NULL GROUP BY a.kind)
          GROUP BY kind HAVING SUM(n) > 0 ORDER BY 2 DESC, 1",
    )?;
    let kinds = stmt
        .query_map([], |r| Ok(hoard_core::Facet { value: r.get(0)?, count: r.get::<_, i64>(1)? as u64 }))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(kinds)
}

pub(super) async fn stats(State(state): State<AppState>) -> ApiResult<Json<Stats>> {
    let llm_enabled = state.settings.get().llm_enabled();
    let conversion_cache_limit = state.settings.get().conversion_cache_bytes();
    let storage = state.blobs.label();
    let downloads = crate::tools::editor_downloads(&state.cfg);
    let editor_downloads =
        [("blender", crate::blender::can_download()), ("unreal", crate::unreal_editor::can_download())]
            .into_iter()
            .filter(|&(_, can)| downloads && can)
            .map(|(name, _)| name.to_owned())
            .collect();
    let kept = SIZES.get(&state.pool).await?;
    // Out of date also while what's kept is too new to be made again yet: Shrink thumbnails can finish just after.
    let (sizes, sizes_refreshing) = (kept.value, kept.refreshing || SIZES.changed());
    let s = db::read(&state.pool, move |c| {
        let one = |sql: &str| -> anyhow::Result<u64> { Ok(c.query_row(sql, [], |r| r.get::<_, i64>(0))? as u64) };
        // Counts are of the library; the archive has its own two.
        let kinds = kind_counts(c)?;
        Ok(Stats {
            assets: kinds.iter().map(|k| k.count).sum(),
            packs: one("SELECT COUNT(*) FROM packs WHERE archived_at IS NULL")?,
            archived_packs: one("SELECT COUNT(*) FROM packs WHERE archived_at IS NOT NULL")?,
            archived_assets: one("SELECT COUNT(*) FROM assets a WHERE a.archived_at IS NOT NULL
                   AND a.pack_id NOT IN (SELECT id FROM packs WHERE archived_at IS NOT NULL)")?,
            blobs: one("SELECT COUNT(*) FROM blobs")?,
            blobs_bad: one("SELECT COUNT(*) FROM blobs WHERE status <> 'ok'")?,
            stored_bytes: sizes.stored_bytes,
            logical_bytes: sizes.logical_bytes,
            jobs_pending: one("SELECT COUNT(*) FROM jobs WHERE status IN ('queued', 'running')")?,
            llm_enabled,
            storage,
            kinds,
            duplicate_assets: sizes.duplicate_assets,
            version: hoard_core::VERSION.to_owned(),
            ffmpeg: crate::ffmpeg::describe(),
            blender: crate::blender::describe(),
            update: crate::updates::available(),
            renderer: crate::analyze::describe_renderer(),
            renderer_hint: crate::analyze::renderer_hint(),
            setup_needed: one("SELECT COUNT(*) FROM locations")? == 0,
            conversion_cache_bytes: sizes.conversion_cache_bytes,
            conversion_cache_limit,
            preview_bytes: sizes.preview_bytes,
            sizes_refreshing,
            editor_downloads,
            paused: crate::pause::current(),
            cache: crate::room::usage(),
        })
    })
    .await?;
    Ok(Json(s))
}

/// The library report, for Settings' Library page. Working it out reads the whole library (seconds, on a big one),
/// so it's kept: the page is answered at once with the one last made, and when the library has changed since, a new
/// one is made in the background; `refreshing` says so, and the page asks again for it.
static LIBRARY: db::Kept<Value> =
    db::Kept::new("the library report", "library-report", library_report, Duration::from_secs(30));

/// How often what's kept is looked at in the background, and made again if the library has changed.
const EVERY: Duration = Duration::from_hours(1);

pub(super) async fn library_stats(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    let got = LIBRARY.get(&state.pool).await?;
    let mut out = (*got.value).clone();
    if let Value::Object(m) = &mut out {
        m.insert("made_at".into(), json!(got.made_at));
        m.insert("refreshing".into(), json!(got.refreshing));
    }
    Ok(Json(out))
}

/// Make the reports soon after the server starts, so the first visit needn't wait, then once an hour when the library
/// has changed; and keep what searches keep up to date all along (see [`db::keep_searches_up`]).
pub(crate) async fn keep_reports(state: AppState) {
    tokio::spawn(db::keep_searches_up(std::sync::Arc::clone(&state)));
    // The first are made in turn with the rest of the work at startup (see `crate::warm_up`).
    loop {
        tokio::time::sleep(EVERY).await;
        make_reports(&state).await;
    }
}

/// Make the reports again where the library has changed since they were made.
pub(crate) async fn make_reports(state: &AppState) {
    if SIZES.changed() {
        SIZES.refresh_logged(&state.pool).await;
    }
    if LIBRARY.changed() {
        LIBRARY.refresh_logged(&state.pool).await;
    }
}

/// What kinds and file types take the space, how tagged and described things are, the biggest packs and files, and
/// how it grew. Archived things aren't counted.
fn library_report(c: &Connection) -> anyhow::Result<Value> {
    let live = db::LIVE;
    let one = |sql: &str| -> anyhow::Result<u64> { Ok(c.query_row(sql, [], |r| r.get::<_, i64>(0))? as u64) };
    // Rows of (text, count, number), as JSON objects with the given keys for the text and the number.
    let rows = |sql: &str, key: &str, third: &str| -> anyhow::Result<Vec<Value>> {
        let mut stmt = c.prepare(sql)?;
        let out = stmt
            .query_map([], |r| {
                Ok(json!({
                    key: r.get::<_, Option<String>>(0)?.unwrap_or_default(),
                    "count": r.get::<_, i64>(1)?,
                    third: r.get::<_, i64>(2)?,
                }))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(out)
    };
    let from = format!("FROM assets a JOIN blobs b ON b.hash = a.blob_hash WHERE {live}");
    // Kinds and packs from what's kept of each pack (`pack_kinds`), less the few assets archived on their own: adding
    // up every asset's file took 20 s on a library of 612,000.
    let archived_alone = "FROM assets a INDEXED BY assets_archived JOIN blobs b ON b.hash = a.blob_hash
                           WHERE a.archived_at IS NOT NULL";
    let kinds = rows(
        &format!(
            "SELECT kind, SUM(n), SUM(s) FROM (
                 SELECT k.kind, k.assets AS n, k.bytes AS s FROM pack_kinds k JOIN packs p ON p.id = k.pack_id
                  WHERE p.archived_at IS NULL
                 UNION ALL
                 SELECT a.kind, -COUNT(*), -SUM(b.size) {archived_alone}
                    AND a.pack_id NOT IN (SELECT id FROM packs WHERE archived_at IS NOT NULL) GROUP BY a.kind)
              GROUP BY kind HAVING SUM(n) > 0 ORDER BY 3 DESC"
        ),
        "value",
        "bytes",
    )?;
    let exts = rows(
        &format!("SELECT a.ext, COUNT(*), SUM(b.size) {from} GROUP BY a.ext ORDER BY 3 DESC LIMIT 12"),
        "value",
        "bytes",
    )?;
    let months = rows(
        &format!(
            "SELECT substr(a.created_at, 1, 7) AS m, COUNT(*), SUM(b.size) {from}
                   GROUP BY m ORDER BY m DESC LIMIT 12"
        ),
        "month",
        "bytes",
    )?;
    let tag_sources = rows(
        &format!(
            "SELECT t.source, COUNT(*), COUNT(DISTINCT t.tag) FROM asset_tags t
                   WHERE t.asset_id IN (SELECT a.id FROM assets a WHERE {live}) GROUP BY t.source ORDER BY 2 DESC"
        ),
        "value",
        "tags",
    )?;
    // Every tag's count along the tags' index, less the archive's: through every asset first, it took 14 s.
    let archived = db::ARCHIVED_IDS;
    let mut tags: Vec<(String, i64)> = c
        .prepare(&format!(
            "SELECT tag, SUM(n) FROM (
                 SELECT tag, COUNT(*) AS n FROM asset_tags GROUP BY tag
                 UNION ALL
                 SELECT tag, -COUNT(*) FROM asset_tags WHERE asset_id IN ({archived}) GROUP BY tag)
              GROUP BY tag HAVING SUM(n) > 0"
        ))?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let distinct_tags = tags.len() as u64;
    tags.sort_by(|a, b| b.1.cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    let top_tags: Vec<Value> = tags.into_iter().take(30).map(|(tag, n)| json!({ "value": tag, "count": n })).collect();
    let mut stmt = c.prepare(&format!(
        "SELECT p.id, p.name, SUM(n), SUM(s) FROM (
             SELECT k.pack_id, k.assets AS n, k.bytes AS s FROM pack_kinds k
             UNION ALL
             SELECT a.pack_id, -COUNT(*), -SUM(b.size) {archived_alone} GROUP BY a.pack_id) x
           JOIN packs p ON p.id = x.pack_id WHERE p.archived_at IS NULL
          GROUP BY p.id HAVING SUM(n) > 0 ORDER BY 4 DESC LIMIT 8"
    ))?;
    let packs = stmt
        .query_map([], |r| {
            Ok(json!({
                "id": r.get::<_, String>(0)?, "name": r.get::<_, String>(1)?,
                "count": r.get::<_, i64>(2)?, "bytes": r.get::<_, i64>(3)?,
            }))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut stmt = c.prepare(&format!(
        // Down the files by size until eight are in the library: from every asset, it took 3 s.
        "SELECT a.id, a.name, a.kind, p.name, b.size FROM blobs b INDEXED BY blobs_size
               CROSS JOIN assets a ON a.blob_hash = b.hash JOIN packs p ON p.id = a.pack_id
              WHERE {live} ORDER BY b.size DESC LIMIT 8"
    ))?;
    let largest = stmt
        .query_map([], |r| {
            Ok(json!({
                "id": r.get::<_, String>(0)?, "name": r.get::<_, String>(1)?, "kind": r.get::<_, String>(2)?,
                "pack_name": r.get::<_, String>(3)?, "bytes": r.get::<_, i64>(4)?,
            }))
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok(json!({
        "kinds": kinds,
        "extensions": exts,
        "months": months,
        "tag_sources": tag_sources,
        "top_tags": top_tags,
        "packs": packs,
        "largest": largest,
        "distinct_tags": distinct_tags,
        "untagged": one(&format!(
            "SELECT COUNT(*) FROM assets a WHERE {live} AND NOT EXISTS (SELECT 1 FROM asset_tags t WHERE t.asset_id = a.id)"
        ))?,
        "described": one(&format!(
            "SELECT COUNT(*) FROM assets a WHERE {live}
               AND COALESCE(a.description, a.source_description, a.ai_description) IS NOT NULL"
        ))?,
        "human_edited": one(&format!("SELECT COUNT(*) FROM assets a WHERE {live} AND a.human_edited = 1"))?,
    }))
}

/// What the server is doing in the background, for the portal's activity indicator: running work (with progress
/// where it's known), then jobs waiting their turn. `{"items": [{"kind", "label", "detail"?, "progress"?, "state",
/// "since", "pack_id"?}]}`.
pub(super) async fn activity(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    let mut items = crate::activity::snapshot();
    let (queued, ai_tagging, editor) = db::call(&state.pool, |c| {
        // In the order they'll run.
        let mut stmt = c.prepare(&format!(
            "SELECT j.id, j.kind, j.pack_id, p.name, j.created_at FROM jobs j LEFT JOIN packs p ON p.id = j.pack_id
             WHERE j.status = 'queued' ORDER BY {}, j.id LIMIT 50",
            db::rank_sql("j.kind")
        ))?;
        let rows = stmt
            .query_map([], |r| {
                Ok((
                    r.get::<_, i64>(0)?,
                    r.get::<_, String>(1)?,
                    r.get::<_, Option<String>>(2)?,
                    r.get::<_, Option<String>>(3)?,
                    r.get::<_, String>(4)?,
                ))
            })?
            .collect::<rusqlite::Result<Vec<_>>>()?;
        // All of it, past the 50 listed, for "Stop all AI tagging".
        let ai_tagging: i64 = c.query_row(
            "SELECT COUNT(*) FROM jobs WHERE kind = ?1 AND status IN ('queued', 'running')",
            [jobs::LLM_TAG],
            |r| r.get(0),
        )?;
        Ok((rows, ai_tagging, editor_waiting(c)?))
    })
    .await?;
    for (id, kind, pack_id, pack, created) in queued {
        items.push(crate::activity::Entry {
            id: u64::MAX - id.unsigned_abs(),
            kind: "job",
            label: jobs::job_label(&kind, pack.as_deref()),
            detail: None,
            progress: None,
            state: "queued",
            since: created,
            pack_id,
            stop: (kind != jobs::INGEST).then(|| jobs::stop_path(id)),
        });
    }
    items.extend(editor);
    Ok(Json(json!({ "items": items, "ai_tagging": ai_tagging })))
}

/// Remote editor exports have no local running job. They stay visibly queued until a worker reports results.
fn editor_waiting(c: &Connection) -> anyhow::Result<Vec<crate::activity::Entry>> {
    let mut stmt = c.prepare("SELECT p.rowid,p.id,p.name,p.created_at,COUNT(*) FROM unreal_status u JOIN assets a ON a.id=u.asset_id JOIN packs p ON p.id=a.pack_id WHERE u.status='needs_editor' AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id=p.id AND j.kind IN ('ingest','unreal_convert') AND j.status IN ('queued','running')) GROUP BY p.id ORDER BY p.created_at LIMIT 50")?;
    let rows = stmt.query_map([], |r| {
        Ok((
            r.get::<_, i64>(0)?,
            r.get::<_, String>(1)?,
            r.get::<_, String>(2)?,
            r.get::<_, String>(3)?,
            r.get::<_, i64>(4)?,
        ))
    })?;
    rows.map(|r| {
        let (id, pack, name, since, count) = r?;
        Ok(crate::activity::Entry {
            id: (1u64 << 62) + id.unsigned_abs(),
            kind: "unreal_waiting",
            label: name,
            detail: Some(format!("{count} {}", crate::i18n::tr!("packs-unreal-needs-editor", count = count))),
            progress: None,
            state: "queued",
            since,
            pack_id: Some(pack),
            stop: None,
        })
    })
    .collect()
}

#[cfg(test)]
mod activity_tests {
    use super::*;
    #[test]
    fn editor_waits_are_grouped_and_yield_to_native_work() {
        let c = db::test_library();
        c.execute("INSERT INTO packs(id,name,status,source,created_at) VALUES ('p','Trees','ready','test','x')", [])
            .unwrap();
        c.execute("INSERT INTO blobs(hash,size,created_at) VALUES ('h',1,'x')", []).unwrap();
        for id in ["one", "two"] {
            c.execute("INSERT INTO assets(id,pack_id,blob_hash,path,name,ext,kind,created_at,updated_at) VALUES (?1,'p','h',?1,?1,'uasset','model','x','x')", [id]).unwrap();
            c.execute("INSERT INTO unreal_status(asset_id,status,updated_at) VALUES (?1,'needs_editor','x')", [id])
                .unwrap();
        }
        let entries = editor_waiting(&c).unwrap();
        assert_eq!(entries.len(), 1);
        assert_eq!(entries[0].state, "queued");
        assert!(entries[0].stop.is_none());
        assert!(entries[0].detail.as_ref().unwrap().contains('2'));
        let encoded = serde_json::to_value(&entries).unwrap();
        assert!(encoded[0]["id"].is_string());
        let job = db::enqueue(&c, jobs::UNREAL, Some("p"), &json!({})).unwrap();
        assert!(editor_waiting(&c).unwrap().is_empty());
        db::finish_job(&c, job, None, None).unwrap();
        assert_eq!(editor_waiting(&c).unwrap().len(), 1);
        c.execute("UPDATE unreal_status SET status='failed'", []).unwrap();
        assert!(editor_waiting(&c).unwrap().is_empty());
    }
}

#[cfg(test)]
mod count_tests {
    use super::*;

    /// The counts kept per pack give what counting every live asset gives: archived packs and assets left out.
    #[test]
    fn kind_counts_match_counting_every_live_asset() {
        let c = db::test_library();
        c.execute_batch(
            "INSERT INTO packs (id, name, status, created_at, archived_at) VALUES
               ('p', 'P', 'ready', 'x', NULL), ('q', 'Q', 'ready', 'x', NULL), ('old', 'Old', 'ready', 'x', 'x');
             INSERT INTO blobs (hash, size, created_at) VALUES ('h', 5, 'x'), ('i', 7, 'x');
             INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, archived_at, created_at, updated_at) VALUES
               ('a', 'p', 'h', 'a.png', 'a', 'png', 'texture', NULL, 'x', 'x'),
               ('b', 'p', 'h', 'b.png', 'b', 'png', 'texture', 'x', 'x', 'x'),
               ('c', 'q', 'i', 'c.fbx', 'c', 'fbx', 'model', NULL, 'x', 'x'),
               ('d', 'q', 'i', 'd.wav', 'd', 'wav', 'audio', 'x', 'x', 'x'),
               ('e', 'old', 'h', 'e.fbx', 'e', 'fbx', 'model', NULL, 'x', 'x');",
        )
        .unwrap();
        let kept: Vec<(String, u64)> = kind_counts(&c).unwrap().into_iter().map(|k| (k.value, k.count)).collect();
        let live = db::LIVE;
        let counted: Vec<(String, u64)> = c
            .prepare(&format!("SELECT a.kind, COUNT(*) FROM assets a WHERE {live} GROUP BY a.kind ORDER BY 2 DESC, 1"))
            .unwrap()
            .query_map([], |r| Ok((r.get(0)?, r.get::<_, i64>(1)? as u64)))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        assert_eq!(kept, counted);
        assert_eq!(kept, [("model".to_owned(), 1), ("texture".to_owned(), 1)]);
        let sum = |sql: &str| c.query_row(sql, [], |r| r.get::<_, i64>(0)).unwrap();
        assert_eq!(
            sum("SELECT SUM(bytes) FROM pack_kinds"),
            sum("SELECT SUM(b.size) FROM assets a JOIN blobs b ON b.hash = a.blob_hash"),
        );
    }

    /// The library report's kinds, packs, biggest files and tags leave out the archive, as counting every live asset
    /// does, though they're no longer worked out that way.
    #[test]
    fn the_library_report_leaves_out_the_archive() {
        let c = db::test_library();
        c.execute_batch(
            "INSERT INTO packs (id, name, status, created_at, archived_at) VALUES
               ('p', 'P', 'ready', 'x', NULL), ('q', 'Q', 'ready', 'x', NULL), ('old', 'Old', 'ready', 'x', 'x');
             INSERT INTO blobs (hash, size, created_at) VALUES ('h', 5, 'x'), ('i', 7, 'x'), ('big', 99, 'x');
             INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, archived_at, created_at, updated_at) VALUES
               ('a', 'p', 'h', 'a.png', 'a', 'png', 'texture', NULL, 'x', 'x'),
               ('b', 'p', 'big', 'b.png', 'b', 'png', 'texture', 'x', 'x', 'x'),
               ('c', 'q', 'i', 'c.fbx', 'c', 'fbx', 'model', NULL, 'x', 'x'),
               ('d', 'q', 'i', 'd.wav', 'd', 'wav', 'audio', 'x', 'x', 'x'),
               ('e', 'old', 'big', 'e.fbx', 'e', 'fbx', 'model', NULL, 'x', 'x');
             INSERT INTO asset_tags (asset_id, tag, source, confidence) VALUES
               ('a', 'wood', 'rule', 1), ('c', 'wood', 'rule', 1), ('c', 'chair', 'rule', 1),
               ('b', 'gone', 'rule', 1), ('e', 'gone', 'rule', 1), ('e', 'wood', 'rule', 1);",
        )
        .unwrap();
        let report = library_report(&c).unwrap();
        assert_eq!(
            report["kinds"],
            json!([{ "value": "model", "count": 1, "bytes": 7 }, { "value": "texture", "count": 1, "bytes": 5 }])
        );
        assert_eq!(
            report["packs"],
            json!([{ "id": "q", "name": "Q", "count": 1, "bytes": 7 }, { "id": "p", "name": "P", "count": 1, "bytes": 5 }])
        );
        let largest: Vec<&str> =
            report["largest"].as_array().unwrap().iter().map(|l| l["id"].as_str().unwrap()).collect();
        assert_eq!(largest, ["c", "a"], "the archive's bigger files left out");
        assert_eq!(report["top_tags"], json!([{ "value": "wood", "count": 2 }, { "value": "chair", "count": 1 }]));
        assert_eq!(report["distinct_tags"], json!(2));
    }
}
