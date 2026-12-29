//! Settings → Issues: what went wrong opening or processing the library's files, in one place.
//!
//! Most of it is read from where it already lives: failed jobs and packs, files whose analysis failed (their
//! `meta.analysis_error`), Unreal packages that didn't convert, damaged stored files and watched packs whose folder
//! is gone. What isn't kept anywhere else (an archive that wouldn't unpack, a file left out of its pack, a model
//! Blender couldn't convert) is recorded in the `issues` table by the code that hit it, and cleared when that code
//! runs again for the same pack or folder.

use std::collections::HashSet;

use anyhow::Result;
use axum::Json;
use axum::extract::State;
use rusqlite::{Connection, OptionalExtension, params};
use serde::Deserialize;
use serde_json::{Value, json};

use crate::error::{ApiResult, AppError};
use crate::i18n::tr;
use crate::{AppState, db, jobs};

/// An archive in an upload that couldn't be unpacked; it's kept in the pack as a plain file.
pub(crate) const UNPACK: &str = "unpack";
/// A file that couldn't be read or stored, so it was left out of its pack.
pub(crate) const FILE: &str = "file";
/// A selected store item or batch that could not be imported.
pub(crate) const STORE_IMPORT: &str = "store_import";
/// Store metadata in an existing pack.
pub(crate) const STORE_FILES: &str = "store_files";
/// A pack whose materials couldn't be worked out.
pub(crate) const MATERIALS: &str = "materials";
/// A material that was found but whose thumbnail couldn't be drawn.
pub(crate) const MATERIAL_THUMB: &str = "material_thumb";
/// A model Blender couldn't convert, so it has no GLB to show in the browser.
pub(crate) const CONVERT: &str = "convert";
/// A watched folder that can't be read, or that came up empty.
pub(crate) const FOLDER: &str = "folder";
/// A file a conversion rule couldn't convert, so it was left as it was.
pub(crate) const REFORMAT: &str = "reformat";

/// Where an issue happened: a pack (and a file in it), or a library location (and a folder in it).
#[derive(Debug, Clone, Copy, Default)]
pub(crate) struct At<'a> {
    pub(crate) pack: Option<&'a str>,
    pub(crate) location: Option<i64>,
    /// A file's path in its pack, a folder, or nothing when it's about the pack or location as a whole.
    pub(crate) subject: &'a str,
}

impl<'a> At<'a> {
    pub(crate) fn pack(pack: &'a str) -> Self {
        Self { pack: Some(pack), ..Self::default() }
    }
    pub(crate) fn file(pack: &'a str, path: &'a str) -> Self {
        Self { pack: Some(pack), location: None, subject: path }
    }
    pub(crate) fn location(location: i64) -> Self {
        Self { location: Some(location), ..Self::default() }
    }
}

/// Record an issue. The same issue seen again (same kind, place and file) is counted, not listed twice.
pub(crate) fn record(conn: &Connection, kind: &str, at: At<'_>, message: &str) -> Result<()> {
    let key = format!("{kind}\u{1f}{}\u{1f}{}\u{1f}{}", at.pack.unwrap_or(""), at.location.unwrap_or(0), at.subject);
    let now = db::now();
    conn.execute(
        "INSERT INTO issues (key, kind, pack_id, location_id, subject, message, first_at, last_at)
         VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?7)
         ON CONFLICT (key) DO UPDATE SET message = excluded.message, count = count + 1, last_at = excluded.last_at",
        params![key, kind, at.pack, at.location, at.subject, message, now],
    )?;
    Ok(())
}

/// [`record`], for code whose own work mustn't fail because the issue couldn't be written down.
pub(crate) fn note(conn: &Connection, kind: &str, at: At<'_>, message: &str) {
    if let Err(e) = record(conn, kind, at, message) {
        tracing::warn!(kind, error = %format!("{e:#}"), "couldn't record an issue");
    }
}

/// [`note`] with a connection of its own, from the pool.
pub(crate) fn note_in(state: &AppState, kind: &str, at: At<'_>, message: &str) {
    match state.pool.get() {
        Ok(conn) => note(&conn, kind, at, message),
        Err(e) => tracing::warn!(kind, error = %e, "couldn't record an issue"),
    }
}

/// After a pack's files were read again (`ids`, the assets read, as a JSON array): those that failed are listed, the
/// rest no longer are. Files that were left out when it was added aren't read again, so they stay listed.
pub(crate) fn read_again(conn: &Connection, pack: &str, ids: &str, failed: &[(String, String)]) -> Result<()> {
    conn.execute(
        "DELETE FROM issues WHERE kind = ?1 AND pack_id = ?2
            AND subject IN (SELECT path FROM assets WHERE id IN (SELECT value FROM json_each(?3)))",
        params![FILE, pack, ids],
    )?;
    for (path, why) in failed {
        note(conn, FILE, At::file(pack, path), why);
    }
    Ok(())
}

/// Forget a pack's or location's issues of these kinds, before the code that records them runs over it again.
pub(crate) fn clear(conn: &Connection, kinds: &[&str], at: At<'_>) {
    for kind in kinds {
        let res = conn.execute(
            "DELETE FROM issues WHERE kind = ?1 AND pack_id IS ?2 AND location_id IS ?3",
            params![kind, at.pack, at.location],
        );
        if let Err(e) = res {
            tracing::warn!(kind, error = %e, "couldn't clear old issues");
        }
    }
}

/// [`clear`] with a connection of its own, from the pool.
pub(crate) fn clear_in(state: &AppState, kinds: &[&str], at: At<'_>) {
    match state.pool.get() {
        Ok(conn) => clear(&conn, kinds, at),
        Err(e) => tracing::warn!(error = %e, "couldn't clear old issues"),
    }
}

/// How many of a group are listed; the rest are counted.
const SHOWN: i64 = 200;

/// One kind of issue, as Settings → Issues shows it. `text` gives its title, its blurb and what the retry button
/// says, when there is one.
struct Group {
    kind: &'static str,
    text: fn() -> (String, String, Option<String>),
    dismiss: bool,
}

const GROUPS: &[Group] = &[
    Group { kind: STORE_IMPORT, text: || (tr!("upload-queue"), tr!("store-wizard-failed"), None), dismiss: true },
    Group {
        kind: db::incidents::KIND,
        text: || (tr!("server-issues-server"), tr!("server-issues-server-blurb"), None),
        dismiss: true,
    },
    Group { kind: "pack", text: || (tr!("server-issues-pack"), tr!("server-issues-pack-blurb"), None), dismiss: false },
    Group {
        kind: "damaged",
        text: || (tr!("server-issues-damaged"), tr!("server-issues-damaged-blurb"), None),
        dismiss: false,
    },
    Group {
        kind: FOLDER,
        text: || {
            (tr!("server-issues-folder"), tr!("server-issues-folder-blurb"), Some(tr!("server-issues-scan-again")))
        },
        dismiss: true,
    },
    Group {
        kind: "missing",
        text: || {
            (tr!("server-issues-missing"), tr!("server-issues-missing-blurb"), Some(tr!("server-issues-scan-again")))
        },
        dismiss: false,
    },
    Group {
        kind: "job",
        text: || (tr!("server-issues-job"), tr!("server-issues-job-blurb"), Some(tr!("server-issues-retry"))),
        dismiss: true,
    },
    Group {
        kind: FILE,
        text: || (tr!("server-issues-file"), tr!("server-issues-file-blurb"), Some(tr!("server-issues-scan-again"))),
        dismiss: true,
    },
    Group {
        kind: UNPACK,
        text: || (tr!("server-issues-unpack"), tr!("server-issues-unpack-blurb"), None),
        dismiss: true,
    },
    Group {
        kind: "read",
        text: || (tr!("server-issues-read"), tr!("server-issues-read-blurb"), Some(tr!("server-issues-reanalyze"))),
        dismiss: false,
    },
    Group {
        kind: "render",
        text: || (tr!("server-issues-render"), tr!("server-issues-render-blurb"), Some(tr!("server-issues-reanalyze"))),
        dismiss: false,
    },
    Group {
        kind: CONVERT,
        text: || {
            (tr!("server-issues-convert"), tr!("server-issues-convert-blurb"), Some(tr!("server-issues-convert-again")))
        },
        dismiss: true,
    },
    Group {
        kind: REFORMAT,
        text: || {
            (
                tr!("server-issues-reformat"),
                tr!("server-issues-reformat-blurb"),
                Some(tr!("server-issues-convert-again")),
            )
        },
        dismiss: true,
    },
    Group {
        kind: "unreal",
        text: || (tr!("server-issues-unreal"), tr!("server-issues-unreal-blurb"), None),
        dismiss: false,
    },
    Group {
        kind: MATERIALS,
        text: || {
            (
                tr!("server-issues-materials"),
                tr!("server-issues-materials-blurb"),
                Some(tr!("server-issues-look-again")),
            )
        },
        dismiss: true,
    },
    Group {
        kind: MATERIAL_THUMB,
        text: || {
            (
                tr!("server-issues-material-thumb"),
                tr!("server-issues-material-thumb-blurb"),
                Some(tr!("server-issues-look-again")),
            )
        },
        dismiss: true,
    },
    Group {
        kind: STORE_FILES,
        text: || {
            (
                tr!("server-issues-store-files"),
                tr!("server-issues-store-files-blurb"),
                Some(tr!("server-issues-read-again")),
            )
        },
        dismiss: true,
    },
];

/// An item of a group, before it's turned into JSON.
#[derive(Default)]
struct Item {
    id: String,
    title: String,
    message: String,
    pack_id: Option<String>,
    pack_name: Option<String>,
    asset_id: Option<String>,
    path: Option<String>,
    location_id: Option<i64>,
    location_name: Option<String>,
    count: i64,
    at: Option<String>,
    retry: bool,
}

impl Item {
    fn json(self) -> Value {
        json!({
            "id": self.id, "title": self.title, "message": self.message, "pack_id": self.pack_id,
            "pack_name": self.pack_name, "asset_id": self.asset_id, "path": self.path,
            "location_id": self.location_id, "location_name": self.location_name, "count": self.count.max(1),
            "at": self.at, "retry": self.retry,
        })
    }
}

/// A group's items (at most [`SHOWN`]) and how many there are in all.
fn items(c: &Connection, kind: &str) -> Result<(Vec<Item>, i64)> {
    if kind == db::incidents::KIND {
        return database_items(c);
    }
    // Each query lists what it shows; the count is the same query without the limit.
    let (sql, map): (&str, fn(&rusqlite::Row<'_>) -> rusqlite::Result<Item>) = match kind {
        "pack" => {
            ("SELECT id, name, error, created_at FROM packs WHERE status = 'failed' ORDER BY created_at DESC", |r| {
                Ok(Item {
                    id: format!("pack:{}", r.get::<_, String>(0)?),
                    pack_id: r.get(0)?,
                    title: r.get(1)?,
                    pack_name: r.get(1)?,
                    message: r.get::<_, Option<String>>(2)?.unwrap_or_default(),
                    at: r.get(3)?,
                    ..Item::default()
                })
            })
        }
        "damaged" => (
            "SELECT b.hash, b.status, a.id, a.pack_id, p.name, a.path, b.verified_at
               FROM blobs b JOIN assets a ON a.blob_hash = b.hash JOIN packs p ON p.id = a.pack_id
              WHERE b.status <> 'ok' ORDER BY p.name, a.path",
            |r| {
                let status: String = r.get(1)?;
                Ok(Item {
                    id: format!("blob:{}:{}", r.get::<_, String>(0)?, r.get::<_, String>(2)?),
                    asset_id: r.get(2)?,
                    pack_id: r.get(3)?,
                    pack_name: r.get(4)?,
                    path: r.get(5)?,
                    title: r.get(5)?,
                    message: if status == "missing" {
                        tr!("server-issues-blob-missing")
                    } else {
                        tr!("server-issues-blob-damaged")
                    },
                    at: r.get(6)?,
                    ..Item::default()
                })
            },
        ),
        "missing" => (
            "SELECT p.id, p.name, p.location_id, l.name, p.folder, p.missing_since
               FROM packs p LEFT JOIN locations l ON l.id = p.location_id
              WHERE p.missing_since IS NOT NULL ORDER BY p.missing_since",
            |r| {
                let folder: Option<String> = r.get(4)?;
                Ok(Item {
                    id: format!("missing:{}", r.get::<_, String>(0)?),
                    pack_id: r.get(0)?,
                    title: r.get(1)?,
                    pack_name: r.get(1)?,
                    location_id: r.get(2)?,
                    location_name: r.get(3)?,
                    message: tr!("server-issues-folder-gone", folder = folder.unwrap_or_default()),
                    at: r.get(5)?,
                    retry: true,
                    ..Item::default()
                })
            },
        ),
        "job" => (
            "SELECT j.id, j.kind, j.pack_id, p.name, j.error, j.updated_at, j.attempts
               FROM jobs j LEFT JOIN packs p ON p.id = j.pack_id
              WHERE j.status = 'failed' AND j.kind NOT IN ('ingest', 'retag') ORDER BY j.id DESC",
            |r| {
                let kind: String = r.get(1)?;
                let pack: Option<String> = r.get(3)?;
                Ok(Item {
                    id: format!("job:{}", r.get::<_, i64>(0)?),
                    title: jobs::job_label(&kind, pack.as_deref()),
                    pack_id: r.get(2)?,
                    pack_name: pack,
                    message: r.get::<_, Option<String>>(4)?.unwrap_or_default(),
                    at: r.get(5)?,
                    count: r.get(6)?,
                    retry: true,
                    ..Item::default()
                })
            },
        ),
        "read" | "render" => (
            if kind == "read" {
                "SELECT a.id, a.pack_id, p.name, a.path, json_extract(a.meta, '$.analysis_error'), a.updated_at
                   FROM assets a JOIN packs p ON p.id = a.pack_id
                  WHERE json_extract(a.meta, '$.analysis_error') IS NOT NULL ORDER BY a.updated_at DESC"
            } else {
                "SELECT a.id, a.pack_id, p.name, a.path, json_extract(a.meta, '$.thumb_error'), a.updated_at
                   FROM assets a JOIN packs p ON p.id = a.pack_id
                  WHERE json_extract(a.meta, '$.thumb_error') IS NOT NULL ORDER BY a.updated_at DESC"
            },
            |r| {
                Ok(Item {
                    id: format!("asset:{}", r.get::<_, String>(0)?),
                    asset_id: r.get(0)?,
                    pack_id: r.get(1)?,
                    pack_name: r.get(2)?,
                    path: r.get(3)?,
                    title: r.get(3)?,
                    message: r.get::<_, Option<String>>(4)?.unwrap_or_default(),
                    at: r.get(5)?,
                    retry: true,
                    ..Item::default()
                })
            },
        ),
        "unreal" => (
            "SELECT u.asset_id, a.pack_id, p.name, a.path, u.reason, u.updated_at
               FROM unreal_status u CROSS JOIN assets a ON a.id = u.asset_id JOIN packs p ON p.id = a.pack_id
              WHERE u.status = 'failed' ORDER BY u.updated_at DESC",
            |r| {
                Ok(Item {
                    id: format!("unreal:{}", r.get::<_, String>(0)?),
                    asset_id: r.get(0)?,
                    pack_id: r.get(1)?,
                    pack_name: r.get(2)?,
                    path: r.get(3)?,
                    title: r.get(3)?,
                    message: r.get::<_, Option<String>>(4)?.unwrap_or_default(),
                    at: r.get(5)?,
                    ..Item::default()
                })
            },
        ),
        _ => return recorded(c, kind),
    };
    let total: i64 = c.query_row(&format!("SELECT COUNT(*) FROM ({sql})"), [], |r| r.get(0))?;
    let mut stmt = c.prepare(&format!("{sql} LIMIT {SHOWN}"))?;
    let rows = stmt.query_map([], map)?.collect::<rusqlite::Result<Vec<_>>>()?;
    Ok((rows, total))
}

/// Server diagnostics are stored independently of the library, with no pack retry action.
fn database_items(c: &Connection) -> Result<(Vec<Item>, i64)> {
    let rows = db::incidents::read(c.path().unwrap_or_default())?;
    let total = rows.len() as i64;
    let rows = rows
        .into_iter()
        .take(SHOWN as usize)
        .map(|i| Item {
            id: format!("server:{}", i.key),
            title: i.operation,
            message: i.message,
            count: i.count,
            at: Some(i.last_at),
            ..Item::default()
        })
        .collect();
    Ok((rows, total))
}

/// A group from the `issues` table.
fn recorded(c: &Connection, kind: &str) -> Result<(Vec<Item>, i64)> {
    let total: i64 = c.query_row("SELECT COUNT(*) FROM issues WHERE kind = ?1", [kind], |r| r.get(0))?;
    let mut stmt = c.prepare(
        "SELECT i.id, i.pack_id, p.name, p.location_id, i.location_id, l.name, i.subject, i.message, i.count,
                i.last_at, (SELECT a.id FROM assets a WHERE a.pack_id = i.pack_id AND a.path = i.subject)
           FROM issues i LEFT JOIN packs p ON p.id = i.pack_id LEFT JOIN locations l ON l.id = i.location_id
          WHERE i.kind = ?1 ORDER BY i.last_at DESC LIMIT ?2",
    )?;
    let rows = stmt
        .query_map(params![kind, SHOWN], |r| {
            let pack_location: Option<i64> = r.get(3)?;
            let subject: String = r.get(6)?;
            let pack_name: Option<String> = r.get(2)?;
            let location_name: Option<String> = r.get(5)?;
            let asset_id: Option<String> = r.get(10)?;
            let title = if subject.is_empty() {
                pack_name.clone().or_else(|| location_name.clone()).unwrap_or_default()
            } else {
                subject.clone()
            };
            Ok(Item {
                id: format!("issue:{}", r.get::<_, i64>(0)?),
                title,
                pack_id: r.get(1)?,
                pack_name,
                location_id: r.get(4)?,
                location_name,
                path: (!subject.is_empty()).then_some(subject),
                message: r.get(7)?,
                count: r.get(8)?,
                at: r.get(9)?,
                // A file left out of an upload is gone with the upload; one in a watched folder is tried again, and
                // one that's in the library is read again with its pack.
                retry: match kind {
                    UNPACK => false,
                    FILE => pack_location.is_some() || asset_id.is_some(),
                    _ => true,
                },
                asset_id,
            })
        })?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    Ok((rows, total))
}

/// `GET /api/admin/issues`: every kind of issue that has any, most serious first.
pub(crate) async fn list(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    let groups = db::call(&state.pool, |c| {
        let mut out = Vec::new();
        for g in GROUPS {
            let (rows, total) = items(c, g.kind)?;
            if total == 0 {
                continue;
            }
            let (title, blurb, retry) = (g.text)();
            out.push(json!({
                "kind": g.kind, "title": title, "blurb": blurb, "retry": retry, "dismiss": g.dismiss,
                "total": total, "items": rows.into_iter().map(Item::json).collect::<Vec<_>>(),
            }));
        }
        Ok(out)
    })
    .await?;
    let total: i64 = groups.iter().filter_map(|g| g["total"].as_i64()).sum();
    Ok(Json(json!({ "total": total, "groups": groups })))
}

/// The issues an action is for: their ids as [`list`] gives them, or every one of a kind.
#[derive(Debug, Deserialize, schemars::JsonSchema)]
pub(crate) struct Pick {
    #[serde(default)]
    ids: Vec<String>,
    #[serde(default)]
    kind: Option<String>,
}

/// The ids of a whole group, for "Retry all" and "Dismiss all".
fn ids_of(c: &Connection, pick: Pick) -> Result<Vec<String>> {
    let mut ids = pick.ids;
    if let Some(kind) = pick.kind {
        if kind == db::incidents::KIND {
            ids.extend(
                db::incidents::read(c.path().unwrap_or_default())?.into_iter().map(|i| format!("server:{}", i.key)),
            );
            return Ok(ids);
        }
        // Everything in the group, not only what's listed.
        let (sql, prefix): (&str, &str) = match kind.as_str() {
            "job" => {
                ("SELECT CAST(id AS TEXT) FROM jobs WHERE status = 'failed' AND kind NOT IN ('ingest', 'retag')", "job")
            }
            "read" => ("SELECT id FROM assets WHERE json_extract(meta, '$.analysis_error') IS NOT NULL", "asset"),
            "render" => ("SELECT id FROM assets WHERE json_extract(meta, '$.thumb_error') IS NOT NULL", "asset"),
            "missing" => ("SELECT id FROM packs WHERE missing_since IS NOT NULL", "missing"),
            _ => ("SELECT CAST(id AS TEXT) FROM issues WHERE kind = ?1", "issue"),
        };
        let mut stmt = c.prepare(sql)?;
        let args: &[&dyn rusqlite::ToSql] = if sql.contains("?1") { &[&kind] } else { &[] };
        let found = stmt.query_map(args, |r| r.get::<_, String>(0))?.collect::<rusqlite::Result<Vec<_>>>()?;
        ids.extend(found.into_iter().map(|id| format!("{prefix}:{id}")));
    }
    Ok(ids)
}

/// `POST /api/admin/issues/dismiss` with `{ids}` or `{kind}`: forget them. Only what Hoard can forget is: an issue
/// it recorded, or a failed job. The rest is the state of the library, and goes away when that's put right.
pub(crate) async fn dismiss(State(state): State<AppState>, Json(chosen): Json<Pick>) -> ApiResult<Json<Value>> {
    let n = db::call(&state.pool, move |c| {
        let ids = ids_of(c, chosen)?;
        let keys: Vec<_> = ids.iter().filter_map(|id| id.strip_prefix("server:").map(str::to_owned)).collect();
        let mut n = if keys.is_empty() { 0 } else { db::incidents::dismiss(c.path().unwrap_or_default(), &keys)? };
        if ids.iter().all(|id| id.starts_with("server:")) {
            return Ok(n);
        }
        let tx = db::transaction(c, "issues::dismiss")?;
        for id in &ids {
            n += match id.split_once(':') {
                Some(("issue", i)) => tx.prepare_cached("DELETE FROM issues WHERE id = ?1")?.execute([i])?,
                Some(("job", i)) => {
                    tx.prepare_cached("DELETE FROM jobs WHERE id = ?1 AND status = 'failed'")?.execute([i])?
                }
                _ => 0,
            };
        }
        tx.commit()?;
        Ok(n)
    })
    .await?;
    Ok(Json(json!({ "dismissed": n })))
}

/// What retrying an issue does.
#[derive(Debug, PartialEq, Eq, Hash)]
enum Redo {
    Job(i64),
    Scan(i64),
    Retag(String),
    Queue(&'static str, String),
    Convert(String),
    /// Convert a pack's Unreal packages again.
    Unreal(String),
}

/// What retrying a recorded issue does, if anything.
fn redo_recorded(c: &Connection, id: &str) -> Result<Option<Redo>> {
    struct Row {
        kind: String,
        pack: Option<String>,
        location: Option<i64>,
        pack_location: Option<i64>,
        asset: Option<String>,
    }
    let row = c
        .query_row(
            "SELECT i.kind, i.pack_id, i.location_id, p.location_id,
                    (SELECT a.id FROM assets a WHERE a.pack_id = i.pack_id AND a.path = i.subject)
               FROM issues i LEFT JOIN packs p ON p.id = i.pack_id WHERE i.id = ?1",
            [id],
            |r| {
                Ok(Row {
                    kind: r.get(0)?,
                    pack: r.get(1)?,
                    location: r.get(2)?,
                    pack_location: r.get(3)?,
                    asset: r.get(4)?,
                })
            },
        )
        .optional()?;
    let Some(row) = row else { return Ok(None) };
    Ok(match row.kind.as_str() {
        FOLDER => row.location.map(Redo::Scan),
        // A file that's in the library couldn't be read again when its pack was re-analyzed; one that isn't was
        // left out when a watched pack was scanned.
        FILE if row.asset.is_some() => row.pack.map(Redo::Retag),
        FILE => row.pack_location.map(Redo::Scan),
        STORE_FILES => row.pack.map(|p| Redo::Queue(jobs::READ_FILES, p)),
        MATERIALS | MATERIAL_THUMB => row.pack.map(|p| Redo::Queue(jobs::MATERIALS, p)),
        CONVERT => row.pack.map(Redo::Convert),
        REFORMAT => row.pack.map(|p| Redo::Queue(jobs::REFORMAT, p)),
        _ => None,
    })
}

/// `POST /api/admin/issues/retry` with `{ids}` or `{kind}`: run again whatever went wrong. A pack is re-analyzed,
/// a folder scanned or a job run once however many of its issues are picked. A recorded issue is forgotten; if it
/// goes wrong again, it's recorded again.
pub(crate) async fn retry(State(state): State<AppState>, Json(chosen): Json<Pick>) -> ApiResult<Json<Value>> {
    let st = std::sync::Arc::clone(&state);
    let n = db::call(&state.pool, move |c| {
        let ids = ids_of(c, chosen)?;
        let mut todo: Vec<Redo> = Vec::new();
        let mut forget = Vec::new();
        for id in &ids {
            let redo = match id.split_once(':') {
                Some(("job", i)) => i.parse().ok().map(Redo::Job),
                Some(("asset", a)) => c
                    .query_row("SELECT pack_id FROM assets WHERE id = ?1", [a], |r| r.get(0))
                    .optional()?
                    .map(Redo::Retag),
                Some(("missing", p)) => c
                    .query_row("SELECT location_id FROM packs WHERE id = ?1", [p], |r| r.get::<_, Option<i64>>(0))
                    .optional()?
                    .flatten()
                    .map(Redo::Scan),
                Some(("issue", i)) => {
                    let redo = redo_recorded(c, i)?;
                    if redo.is_some() {
                        forget.push(i.to_owned());
                    }
                    redo
                }
                _ => None,
            };
            if let Some(r) = redo
                && !todo.contains(&r)
            {
                todo.push(r);
            }
        }
        redo(c, &st, &todo, &forget)?;
        Ok(todo.len())
    })
    .await?;
    if n == 0 {
        return Err(AppError::bad_request(tr!("error-nothing-to-retry")));
    }
    state.wake.notify_one();
    Ok(Json(json!({ "started": n })))
}

/// Do what retrying calls for, and forget the recorded issues it answers.
fn redo(c: &Connection, st: &AppState, todo: &[Redo], forget: &[String]) -> Result<()> {
    let now = db::now();
    for r in todo {
        match r {
            Redo::Job(id) => {
                c.prepare_cached(
                    "UPDATE jobs SET status = 'queued', attempts = 0, error = NULL, run_after = ?2, updated_at = ?2
                     WHERE id = ?1 AND status = 'failed'",
                )?
                .execute(params![id, now])?;
            }
            Redo::Scan(loc) => crate::scan::enqueue(c, st, *loc, true)?,
            Redo::Retag(pack) => {
                db::atomically(c, "issues::retag", |c| {
                    if !db::job_pending(c, jobs::RETAG, Some(pack), None)? {
                        db::set_pack_status(c, pack, hoard_core::PackStatus::Ingesting, None)?;
                        db::enqueue(c, jobs::RETAG, Some(pack), &json!({ "then_llm": false }))?;
                    }
                    Ok(())
                })?;
            }
            Redo::Queue(kind, pack) => {
                db::enqueue_unless_pending(c, kind, Some(pack), &json!({}))?;
            }
            Redo::Convert(pack) => crate::convert::maybe_enqueue(st, c, pack)?,
            Redo::Unreal(pack) => {
                db::atomically(c, "issues::unreal", |c| {
                    if !db::job_pending(c, jobs::UNREAL, Some(pack), None)? {
                        crate::extract::enqueue_with(st, c, pack, None)?;
                    }
                    Ok(())
                })?;
            }
        }
    }
    let forget: HashSet<&String> = forget.iter().collect();
    for i in forget {
        c.prepare_cached("DELETE FROM issues WHERE id = ?1")?.execute([i])?;
    }
    Ok(())
}

/// Run again what failed only because the disk or memory ran out, as the issues page would: work like that waits for
/// room now, but failed outright before. Called when the server starts; returns how much it started again.
pub(crate) fn retry_what_ran_out(c: &Connection, st: &AppState) -> Result<usize> {
    let (todo, forget) = what_ran_out(c, &st.cfg.staging_dir())?;
    redo(c, st, &todo, &forget)?;
    Ok(todo.len())
}

/// The assets that couldn't be read or drawn, and why. Its WHERE is the `assets_errored` index's, word for word, so
/// it reads only those rather than every asset's meta.
const UNREADABLE: &str =
    "SELECT pack_id, COALESCE(json_extract(meta, '$.analysis_error'), json_extract(meta, '$.thumb_error')) FROM assets
      WHERE json_extract(meta, '$.analysis_error') IS NOT NULL OR json_extract(meta, '$.thumb_error') IS NOT NULL";

/// What [`retry_what_ran_out`] does again, and the recorded issues that answers. A failed pack it starts again is
/// marked busy here.
fn what_ran_out(c: &Connection, staging: &std::path::Path) -> Result<(Vec<Redo>, Vec<String>)> {
    let ran_out = |message: &str| crate::pause::said_ran_out(message).is_some();
    let mut todo: Vec<Redo> = Vec::new();
    let mut add = |r: Redo| {
        if !todo.contains(&r) {
            todo.push(r);
        }
    };

    // Failed jobs. A failed import or re-analysis failed its pack too; the pack is busy again once it's queued.
    let failed: Vec<(i64, String, Option<String>, String, String)> = c
        .prepare("SELECT id, kind, pack_id, error, payload FROM jobs WHERE status = 'failed' AND error IS NOT NULL")?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?, r.get(4)?)))?
        .collect::<rusqlite::Result<_>>()?;
    for (id, kind, pack, error, payload) in failed {
        if !ran_out(&error) {
            continue;
        }
        if kind == jobs::INGEST
            && let Some(pack) = &pack
            && crate::locations::watched_root(c, pack)?.is_none()
        {
            // An upload's files wait in staging until its import is done; with them gone there's nothing to read.
            let from = serde_json::from_str::<Value>(&payload).ok().and_then(|p| p["from"].as_str().map(str::to_owned));
            if !staging.join(from.as_deref().unwrap_or(pack)).is_dir() {
                continue;
            }
        }
        if (kind == jobs::INGEST || kind == jobs::RETAG)
            && let Some(pack) = &pack
            && db::get_pack(c, pack)?.is_some_and(|p| p.status == hoard_core::PackStatus::Failed)
        {
            db::set_pack_status(c, pack, hoard_core::PackStatus::Ingesting, None)?;
        }
        add(Redo::Job(id));
    }

    // Files that couldn't be read or drawn: their pack is read again.
    let unreadable: Vec<(String, String)> =
        c.prepare(UNREADABLE)?.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
    for (pack, error) in unreadable {
        if ran_out(&error) {
            add(Redo::Retag(pack));
        }
    }

    // Unreal packages that failed to convert: the pack's conversion runs again.
    let conversions: Vec<(String, String)> = c
        .prepare(
            "SELECT a.pack_id, u.reason FROM unreal_status u JOIN assets a ON a.id = u.asset_id
              WHERE u.status = 'failed' AND u.reason IS NOT NULL",
        )?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    for (pack, reason) in conversions {
        if ran_out(&reason) {
            add(Redo::Unreal(pack));
        }
    }

    // Recorded issues, as retrying them would.
    let recorded: Vec<(String, String)> = c
        .prepare("SELECT CAST(id AS TEXT), COALESCE(message, '') FROM issues")?
        .query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    let mut forget = Vec::new();
    for (id, message) in recorded {
        if ran_out(&message)
            && let Some(r) = redo_recorded(c, &id)?
        {
            forget.push(id);
            add(r);
        }
    }
    Ok((todo, forget))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn unreadable_assets_are_found_by_their_index() {
        let c = db::test_library();
        let plan: Vec<String> = c
            .prepare(&format!("EXPLAIN QUERY PLAN {UNREADABLE}"))
            .unwrap()
            .query_map([], |r| r.get(3))
            .unwrap()
            .map(Result::unwrap)
            .collect();
        assert!(plan.iter().any(|p| p.contains("assets_errored")), "{plan:?}");
    }

    fn pool() -> (tempfile::TempDir, db::Pool) {
        let dir = tempfile::tempdir().unwrap();
        let pool = db::open(&dir.path().join("hoard.db"), dir.path()).unwrap();
        (dir, pool)
    }

    #[test]
    fn what_ran_out_of_room_is_done_again_and_nothing_else() {
        let (dir, pool) = pool();
        let c = pool.get().unwrap();
        let now = db::now();
        for (id, status) in [("p1", "failed"), ("p2", "failed"), ("p3", "ready")] {
            c.execute(
                "INSERT INTO packs (id, name, status, error, created_at) VALUES (?1, ?1, ?2, 'x', ?3)",
                params![id, status, now],
            )
            .unwrap();
        }
        let staging = dir.path().join("staging");
        std::fs::create_dir_all(staging.join("p1")).unwrap();
        let job = |kind: &str, pack: &str, error: &str| {
            db::enqueue(&c, kind, Some(pack), &json!({})).unwrap();
            let id = c.last_insert_rowid();
            c.execute("UPDATE jobs SET status = 'failed', error = ?2 WHERE id = ?1", params![id, error]).unwrap();
            id
        };
        let full = job(jobs::INGEST, "p1", "write: No space left on device (os error 28)");
        // Its upload's files are gone: nothing to import again.
        let gone = job(jobs::INGEST, "p2", "No space left on device (os error 28)");
        let broken = job(jobs::REFORMAT, "p3", "not a PNG");
        let memory = job(jobs::REFORMAT, "p3", "memory allocation of 1 bytes failed: Cannot allocate memory");
        c.execute_batch(
            "INSERT INTO blobs (hash, size, created_at, status) VALUES ('h', 1, 'x', 'ok');
             INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, created_at, updated_at) VALUES
               ('a1', 'p3', 'h', 'A.uasset', 'A', 'uasset', 'other', 'x', 'x'),
               ('a2', 'p3', 'h', 'B.uasset', 'B', 'uasset', 'other', 'x', 'x');
             INSERT INTO unreal_status (asset_id, status, reason, updated_at) VALUES
               ('a1', 'failed', 'Ran out of memory allocating 512 bytes', 'x'),
               ('a2', 'failed', 'no editor', 'x');",
        )
        .unwrap();

        let (todo, forget) = what_ran_out(&c, &staging).unwrap();
        assert_eq!(forget, Vec::<String>::new());
        assert!(todo.contains(&Redo::Job(full)));
        assert!(todo.contains(&Redo::Job(memory)));
        assert!(todo.contains(&Redo::Unreal("p3".into())));
        assert!(!todo.contains(&Redo::Job(gone)));
        assert!(!todo.contains(&Redo::Job(broken)));
        let status =
            |p: &str| c.query_row("SELECT status FROM packs WHERE id = ?1", [p], |r| r.get::<_, String>(0)).unwrap();
        assert_eq!(status("p1"), "ingesting");
        assert_eq!(status("p2"), "failed");
    }

    #[test]
    fn the_same_issue_is_counted_and_cleared() {
        let (_dir, pool) = pool();
        let c = pool.get().unwrap();
        let now = db::now();
        c.execute("INSERT INTO packs (id, name, status, created_at) VALUES ('p1', 'Pack', 'ready', ?1)", [&now])
            .unwrap();
        record(&c, FILE, At::file("p1", "a/b.png"), "bad").unwrap();
        record(&c, FILE, At::file("p1", "a/b.png"), "worse").unwrap();
        record(&c, FILE, At::file("p1", "a/c.png"), "bad").unwrap();
        record(&c, MATERIALS, At::pack("p1"), "no").unwrap();
        let (rows, total) = recorded(&c, FILE).unwrap();
        assert_eq!(total, 2);
        let b = rows.iter().find(|i| i.path.as_deref() == Some("a/b.png")).unwrap();
        assert_eq!((b.count, b.message.as_str()), (2, "worse"));
        // An uploaded pack's left-out files can't be tried again.
        assert!(!b.retry);

        clear(&c, &[FILE], At::pack("p1"));
        assert_eq!(recorded(&c, FILE).unwrap().1, 0);
        assert_eq!(recorded(&c, MATERIALS).unwrap().1, 1);
        // Deleting the pack takes its issues with it.
        c.execute("DELETE FROM packs WHERE id = 'p1'", []).unwrap();
        assert_eq!(recorded(&c, MATERIALS).unwrap().1, 0);
    }

    #[test]
    fn server_incidents_are_separate_from_actionable_library_issues() {
        let (_dir, pool) = pool();
        let writer = pool.get().unwrap();
        let reader = pool.get().unwrap();
        let tx = db::transaction(&writer, "retag::test").unwrap();
        db::incidents::note(writer.path().unwrap(), "retag::test", "job=103 pack=fixture held=5s token=private");
        let (rows, total) = items(&reader, db::incidents::KIND).unwrap();
        assert_eq!(total, 1);
        assert_eq!(rows[0].title, "retag::test");
        assert!(rows[0].message.contains("103") && !rows[0].message.contains("private"));
        assert!(rows[0].id.starts_with("server:"));
        assert!(!rows[0].retry);
        assert_eq!(recorded(&reader, FILE).unwrap().1, 0);
        let ids = ids_of(&reader, Pick { ids: Vec::new(), kind: Some(db::incidents::KIND.into()) }).unwrap();
        assert_eq!(ids, [rows[0].id.clone()]);
        let keys = ids.iter().map(|i| i.strip_prefix("server:").unwrap().to_owned()).collect::<Vec<_>>();
        assert_eq!(db::incidents::dismiss(reader.path().unwrap(), &keys).unwrap(), 1);
        assert_eq!(items(&reader, db::incidents::KIND).unwrap().1, 0);
        assert!(!writer.is_autocommit());
        tx.commit().unwrap();
    }

    #[test]
    fn every_group_query_runs() {
        let (_dir, pool) = pool();
        let c = pool.get().unwrap();
        for g in GROUPS {
            let (rows, total) = items(&c, g.kind).unwrap();
            assert!(rows.is_empty() && total == 0, "{}", g.kind);
        }
    }

    /// A damaged file and a failed Unreal conversion are listed, each found from the few there are, not by going
    /// through every file.
    #[test]
    fn damaged_files_and_failed_conversions_are_listed() {
        let (_dir, pool) = pool();
        let c = pool.get().unwrap();
        c.execute_batch(
            "INSERT INTO packs (id, name, status, created_at) VALUES ('p1', 'Kit', 'ready', 'x');
             INSERT INTO blobs (hash, size, created_at, status) VALUES ('ok', 1, 'x', 'ok'), ('bad', 1, 'x', 'missing');
             INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, created_at, updated_at) VALUES
               ('a', 'p1', 'ok', 'a.uasset', 'a', 'uasset', 'other', 'x', 'x'),
               ('b', 'p1', 'bad', 'b.png', 'b', 'png', 'texture', 'x', 'x');
             INSERT INTO unreal_status (asset_id, status, reason, updated_at) VALUES ('a', 'failed', 'no editor', 'x');",
        )
        .unwrap();
        let (rows, total) = items(&c, "damaged").unwrap();
        assert_eq!((total, rows[0].asset_id.as_deref()), (1, Some("b")));
        let (rows, total) = items(&c, "unreal").unwrap();
        assert_eq!((total, rows[0].message.as_str()), (1, "no editor"));
        let plan = |sql: &str| -> String {
            c.prepare(&format!("EXPLAIN QUERY PLAN {sql}"))
                .unwrap()
                .query_map([], |r| r.get::<_, String>(3))
                .unwrap()
                .map(Result::unwrap)
                .collect::<Vec<_>>()
                .join(" | ")
        };
        assert!(plan("SELECT hash FROM blobs b WHERE b.status <> 'ok'").contains("blobs_bad"));
        let unreal = plan(
            "SELECT u.asset_id FROM unreal_status u CROSS JOIN assets a ON a.id = u.asset_id
              WHERE u.status = 'failed' ORDER BY u.updated_at DESC",
        );
        assert!(unreal.contains("unreal_status_failed"), "{unreal}");
    }
}
