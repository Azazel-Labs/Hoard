//! Get content out of Unreal packages and into common formats, with Hoard's own reader (`hoard-unreal`):
//! textures to PNG/EXR, sounds to WAV, materials and data tables to JSON. The converted file takes over the
//! asset (same id, links, collections and tags), and `asset_origin` remembers what it was. The original package is
//! kept or discarded per the job's mode.
//!
//! Packages only Unreal Editor can convert (meshes, animations, raw sources Unreal stored Oodle-compressed) are
//! recorded in
//! `unreal_status`; `hoard unreal-worker` picks those up, exports them headless, and uploads the results through
//! [`replace_asset`].

use std::collections::HashMap;
use std::path::Path;

use anyhow::{Context, Result};
use hoard_core::{AssetKind, AssetOrigin, PendingPackage, UnrealPackStatus, UnrealStatus};
use hoard_unreal::convert::{self, Outcome, TextureSettings};
use rusqlite::{Connection, OptionalExtension, Transaction, params};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

use crate::blobs::StoredBlob;
use crate::config::UnrealConvert;
use crate::{AppState, db, jobs};

/// Job payload for [`jobs::UNREAL`].
#[derive(Debug, Clone, Copy, Default, Serialize, Deserialize)]
pub(crate) struct Request {
    /// Discard the original packages once converted.
    #[serde(default)]
    pub(crate) discard_originals: bool,
    /// Delete packages that have no common format at all (Blueprints, levels, …).
    #[serde(default)]
    pub(crate) drop_unsupported: bool,
    /// Set when queued by ingest: finish the ingest pipeline afterwards (with or without the LLM stage).
    #[serde(default)]
    pub(crate) then_llm: Option<bool>,
}

/// After ingest: queue conversion if the pack has Unreal packages and conversion is on. Returns whether it did;
/// the conversion job then finishes the ingest pipeline.
pub(crate) fn maybe_enqueue(state: &AppState, conn: &Connection, pack_id: &str) -> Result<bool> {
    enqueue_with(state, conn, pack_id, Some(true))
}

/// Queue conversion if the pack has Unreal packages and conversion is on, finishing the ingest pipeline after it
/// when `then_llm` says to. Returns whether it did.
pub(crate) fn enqueue_with(state: &AppState, conn: &Connection, pack_id: &str, then_llm: Option<bool>) -> Result<bool> {
    let mode = state.settings.get().unreal_convert;
    // Fab imports need native and worker exports, regardless of manual-import preferences.
    let fab = crate::fab::is_import(conn, pack_id)?;
    if (!fab && mode == UnrealConvert::Off) || count_packages(conn, pack_id)? == 0 {
        return Ok(false);
    }
    // A watched folder's packages stay: they're files Hoard doesn't own, and a rescan would only find them again.
    let discard = !fab && mode == UnrealConvert::Replace && crate::locations::watched_root(conn, pack_id)?.is_none();
    let req = Request { discard_originals: discard, drop_unsupported: false, then_llm };
    db::enqueue(conn, jobs::UNREAL, Some(pack_id), &serde_json::to_value(req)?)?;
    state.wake.notify_one();
    Ok(true)
}

fn count_packages(conn: &Connection, pack_id: &str) -> Result<i64> {
    Ok(conn.query_row(
        "SELECT COUNT(*) FROM assets WHERE pack_id = ?1 AND ext IN ('uasset', 'umap')",
        [pack_id],
        |r| r.get(0),
    )?)
}

/// Where a converted file goes.
enum Target {
    /// A new path: same folder and name, new extension.
    Path(String),
    /// The pack already ships this exact file (the PNG next to its .uasset): this asset id.
    Twin(String),
}

/// Where this asset's converted file goes. Its own name is free to it: what was converted before is often converted again
/// to the same type.
fn target(conn: &Connection, pack_id: &str, asset_id: &str, path: &str, ext: &str, hash: &str) -> Result<Target> {
    let stem = path.rsplit_once('.').map_or(path, |(s, _)| s);
    for candidate in [format!("{stem}.{ext}"), format!("{stem}.unreal.{ext}")] {
        let existing: Option<(String, String)> = conn
            .query_row(
                "SELECT id, blob_hash FROM assets WHERE pack_id = ?1 AND path = ?2 AND id != ?3",
                params![pack_id, candidate, asset_id],
                |r| Ok((r.get(0)?, r.get(1)?)),
            )
            .optional()?;
        match existing {
            None => return Ok(Target::Path(candidate)),
            Some((id, h)) if h == hash => return Ok(Target::Twin(id)),
            Some(_) => {}
        }
    }
    Ok(Target::Path(format!("{stem}.{}.{ext}", &hash[..8])))
}

/// What a converted asset came from.
#[derive(Debug, Clone, Default)]
pub(crate) struct Origin {
    pub(crate) class: Option<String>,
    pub(crate) engine: Option<String>,
    pub(crate) dependencies: Vec<String>,
    pub(crate) method: &'static str,
    pub(crate) notes: Vec<String>,
    /// Which code, at which revision, made the file and how ("hoard-unreal r2: PNG source, red and blue put right").
    /// Empty says only Hoard's version and the method.
    pub(crate) converter: String,
    /// How Unreal reads a texture's pixels.
    pub(crate) texture: Option<TextureSettings>,
    /// What an Unreal material's inputs are fed, or the switches an instance of one sets (see [`wiring`]).
    pub(crate) material: Option<Value>,
}

/// What [`Origin::converter`] says for a file made by `hoard-unreal` the way `how` says.
pub(crate) fn native_converter(how: &str) -> String {
    format!("hoard-unreal r{}: {how}", convert::REVISION)
}

/// Swap an asset's file for a converted one, recording where it came from. Returns false when the converted file
/// duplicated one already in the pack and the asset was folded into it instead.
pub(crate) fn replace_asset(
    tx: &Transaction<'_>,
    asset_id: &str,
    new: &StoredBlob,
    new_ext: &str,
    origin: &Origin,
    keep_original: bool,
) -> Result<bool> {
    let now = db::now();
    let (pack_id, path, ext, old_hash): (String, String, String, String) = tx
        .query_row("SELECT pack_id, path, ext, blob_hash FROM assets WHERE id = ?1", [asset_id], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
        })
        .optional()?
        .context("asset is gone")?;
    // Fab exports may need this package as a dependency on a later worker retry. finish_pack releases it.
    let keep_original = keep_original || crate::fab::is_import(tx, &pack_id)?;
    // Converting twice keeps the first origin (the package, not an intermediate file), and its hash for good.
    let prior: Option<(String, String, Option<String>, Option<String>)> = tx
        .query_row("SELECT path, ext, blob_hash, orig_hash FROM asset_origin WHERE asset_id = ?1", [asset_id], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
        })
        .optional()?;
    let again = prior.is_some();
    let (orig_path, orig_ext, orig_kept, orig_hash) = match prior {
        Some((p, e, kept, hash)) => {
            let hash = hash.or_else(|| kept.clone());
            (p, e, kept, hash)
        }
        None => (path.clone(), ext.clone(), Some(old_hash.clone()), Some(old_hash)),
    };
    tx.execute(
        "INSERT INTO blobs (hash, size, created_at) VALUES (?1, ?2, ?3) ON CONFLICT DO NOTHING",
        params![new.hash, new.size as i64, now],
    )?;
    let deps = json!(origin.dependencies).to_string();
    let notes = origin.notes.join("; ");
    let kept = orig_kept.filter(|_| keep_original);
    let converter = if origin.converter.is_empty() {
        format!("hoard {} {}", env!("CARGO_PKG_VERSION"), origin.method)
    } else {
        origin.converter.clone()
    };
    let texture = origin.texture.map(|t| json!(t).to_string());
    let material = origin.material.as_ref().map(Value::to_string);
    // A second conversion adds to the record of the first rather than replacing it.
    let record = |target_id: &str| -> rusqlite::Result<usize> {
        tx.execute(
            "INSERT INTO asset_origin (asset_id, path, ext, blob_hash, orig_hash, class, engine, dependencies, method,
                                       notes, converter, converted_at, texture, material)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9, ?10, ?11, ?12, ?13, ?14)
             ON CONFLICT (asset_id) DO UPDATE SET blob_hash = CASE WHEN ?4 IS NULL THEN NULL ELSE blob_hash END,
                 orig_hash = COALESCE(asset_origin.orig_hash, excluded.orig_hash),
                 method = excluded.method, notes = excluded.notes,
                 converter = COALESCE(asset_origin.converter, 'unrecorded') || '; then ' || excluded.converter,
                 texture = COALESCE(asset_origin.texture, excluded.texture),
                 material = COALESCE(asset_origin.material, excluded.material), converted_at = excluded.converted_at",
            params![
                target_id,
                orig_path,
                orig_ext,
                kept,
                orig_hash,
                origin.class,
                origin.engine,
                deps,
                origin.method,
                notes,
                converter,
                now,
                texture,
                material
            ],
        )
    };
    // One named `.unreal` because its name was taken gets it if it's free by now.
    let named = path
        .strip_suffix(&format!(".unreal.{ext}"))
        .filter(|_| again)
        .map_or_else(|| path.clone(), |stem| format!("{stem}.{ext}"));
    let new_path = match target(tx, &pack_id, asset_id, &named, new_ext, &new.hash)? {
        Target::Path(p) => p,
        Target::Twin(twin) => {
            // The twin stands in for the package from now on, unless it already has an origin of its own.
            let has_origin: bool =
                tx.query_row("SELECT EXISTS (SELECT 1 FROM asset_origin WHERE asset_id = ?1)", [&twin], |r| r.get(0))?;
            if !has_origin {
                record(&twin)?;
                tx.execute(MARK_REREAD, [&twin])?;
            }
            tx.execute("DELETE FROM assets WHERE id = ?1", [asset_id])?;
            return Ok(false);
        }
    };
    let kind = AssetKind::from_ext(new_ext);
    tx.execute(
        "UPDATE assets SET blob_hash = ?2, path = ?3, ext = ?4, kind = ?5, words = ?6, updated_at = ?7 WHERE id = ?1",
        params![asset_id, new.hash, new_path, new_ext, kind.as_str(), crate::tagger::fts_words(&new_path), now],
    )?;
    // Previews made from the package (the recovered source, the multi-view sheet) are superseded.
    tx.execute(
        "DELETE FROM derivatives WHERE asset_id = ?1 AND (kind IN ('source', 'views') OR kind LIKE 'as:%')",
        [asset_id],
    )?;
    tx.execute("DELETE FROM unreal_status WHERE asset_id = ?1", [asset_id])?;
    record(asset_id)?;
    tx.execute(MARK_REREAD, [asset_id])?;
    Ok(true)
}

/// Marks an asset whose file was swapped and hasn't been read since. Reading it writes its meta anew, without the mark.
/// What it was made from is there at once rather than after the reading: Unreal Editor may start on the pack before
/// that, and the worker finds the originals its meshes need (their materials) by it.
const MARK_REREAD: &str = "UPDATE assets SET meta = json_set(COALESCE(meta, '{}'), '$.reread', 1, '$.converted_from',
        (SELECT path FROM asset_origin WHERE asset_id = ?1)) WHERE id = ?1";

/// Queue reading again what came back from Unreal Editor, which sends a big pack in dozens of batches. Sounds are read
/// by themselves. Anything else is read with its whole pack: models are drawn with their textures, and materials are
/// made of several files. Returns whether there was anything to read.
pub(crate) fn reread_replaced(conn: &Connection, pack_id: &str) -> Result<bool> {
    let replaced: Vec<(String, bool)> = conn
        .prepare_cached(
            "SELECT id, kind = ?2 FROM assets WHERE pack_id = ?1 AND json_extract(meta, '$.reread') = 1 ORDER BY id",
        )?
        .query_map(params![pack_id, AssetKind::Audio.as_str()], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    if replaced.is_empty() {
        return Ok(false);
    }
    if replaced.iter().all(|(_, sound)| *sound) {
        let ids: Vec<String> = replaced.into_iter().map(|(id, _)| id).collect();
        db::enqueue_retag_some(conn, pack_id, &ids)?;
    } else {
        db::enqueue_retag(conn, pack_id, false)?;
    }
    Ok(true)
}

/// Record why a package wasn't converted.
pub(crate) fn set_status(
    conn: &Connection,
    asset_id: &str,
    status: &str,
    class: Option<&str>,
    reason: &str,
) -> Result<()> {
    conn.execute(
        "INSERT INTO unreal_status (asset_id, status, class, reason, updated_at) VALUES (?1, ?2, ?3, ?4, ?5)
         ON CONFLICT (asset_id) DO UPDATE SET status = excluded.status, class = excluded.class,
             reason = excluded.reason, updated_at = excluded.updated_at",
        params![asset_id, status, class, reason, db::now()],
    )?;
    Ok(())
}

/// Classes the bundled Unreal worker actually exports (`tools/unreal_export.py`).
pub(crate) fn editor_can_export(class: Option<&str>) -> bool {
    class.is_some_and(hoard_unreal::editor::exports)
}

/// The largest package read into memory.
const MAX_READ: u64 = 512 * 1024 * 1024;

/// Convert one package's bytes, off the async runtime.
fn convert_file(local: &Path) -> (Outcome, Origin) {
    // Inspect large sources by their header; a worker can export them without loading them into Hoard.
    if std::fs::metadata(local).is_ok_and(|m| m.len() > MAX_READ) {
        let pkg = match hoard_unreal::read(local) {
            Ok(pkg) => pkg,
            Err(e) => return (Outcome::Failed(format!("{e:#}")), Origin::default()),
        };
        let outcome = if editor_can_export(pkg.class.as_deref()) {
            Outcome::NeedsEditor("large source package: export with Unreal Editor".into())
        } else {
            Outcome::Unsupported("large package without a portable editor export".into())
        };
        return (
            outcome,
            Origin {
                class: pkg.class,
                engine: Some(pkg.engine),
                dependencies: pkg.dependencies,
                method: "native",
                ..Origin::default()
            },
        );
    }
    let data = match std::fs::read(local) {
        Ok(d) => d,
        Err(e) => return (Outcome::Failed(format!("read: {e}")), Origin::default()),
    };
    let pkg = match hoard_unreal::parse(&data) {
        Ok(p) => p,
        Err(e) => return (Outcome::Failed(format!("{e:#}")), Origin::default()),
    };
    let origin = Origin {
        class: pkg.class.clone(),
        engine: Some(pkg.engine.clone()).filter(|e| !e.is_empty()),
        dependencies: pkg.dependencies.clone(),
        method: "native",
        notes: Vec::new(),
        converter: String::new(),
        texture: convert::texture_settings(&data, &pkg),
        material: wiring(&data, &pkg),
    };
    (convert::convert(&data, &pkg), origin)
}

/// Counts for one run, reported in the log and the job result.
#[derive(Debug, Default, Clone, Copy, Serialize)]
pub(crate) struct Summary {
    pub(crate) converted: usize,
    pub(crate) merged: usize,
    pub(crate) needs_editor: usize,
    pub(crate) unsupported: usize,
    pub(crate) dropped: usize,
    pub(crate) failed: usize,
}

pub(crate) async fn convert_pack(state: &AppState, pack_id: &str, mut req: Request) -> Result<Summary> {
    let pid = pack_id.to_owned();
    if req.discard_originals {
        let pid = pid.clone();
        req.discard_originals =
            db::call(&state.pool, move |c| crate::locations::watched_root(c, &pid)).await?.is_none();
    }
    let todo: Vec<(String, String, String)> = db::call(&state.pool, move |c| {
        let mut stmt =
            c.prepare("SELECT id, path, blob_hash FROM assets WHERE pack_id = ?1 AND ext IN ('uasset', 'umap')")?;
        let rows: Vec<(String, String, String)> =
            stmt.query_map([&pid], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.collect::<rusqlite::Result<_>>()?;
        // A copy made for Fortnite's editor beside the Unreal Engine one is left as it is (see `UefnCopies`): what
        // was said of its packages before goes, so the editor isn't sent them and they don't count as failed.
        let mut paths = c.prepare("SELECT path FROM assets WHERE pack_id = ?1")?;
        let paths: Vec<String> = paths.query_map([&pid], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
        let uefn = hoard_core::UefnCopies::of(paths.iter().map(String::as_str));
        let (skipped, rows): (Vec<_>, Vec<_>) = rows.into_iter().partition(|(_, path, _)| uefn.skips(path));
        if !skipped.is_empty() {
            let tx = db::transaction(c, "extract::convert_pack::skip_uefn")?;
            for (id, ..) in &skipped {
                tx.prepare_cached("DELETE FROM unreal_status WHERE asset_id = ?1")?.execute([id])?;
            }
            tx.commit()?;
            tracing::info!(pack = %pid, packages = skipped.len(), "left the pack's UEFN copy alone, as it has an Unreal Engine one");
        }
        Ok(rows)
    })
    .await?;
    // Discarding applies to originals kept by earlier runs too.
    let released = if req.discard_originals {
        let pid = pack_id.to_owned();
        db::call(&state.pool, move |c| {
            Ok(c.execute(
                "UPDATE asset_origin SET blob_hash = NULL
                 WHERE blob_hash IS NOT NULL AND asset_id IN (SELECT id FROM assets WHERE pack_id = ?1)",
                [&pid],
            )?)
        })
        .await?
    } else {
        0
    };
    // What the conversion may leave unused, read before it: packages dropped or deleted once done have no row after.
    let pid = pack_id.to_owned();
    let before = db::call(&state.pool, move |c| jobs::pack_blobs(c, &pid)).await?;
    tokio::fs::create_dir_all(state.cfg.tmp_dir()).await?;
    // Goes when this returns, however it ends; one a stopped server left is cleared when it starts (`leftovers`).
    let scratch = tempfile::Builder::new().prefix(&format!("unreal-{pack_id}-")).tempdir_in(state.cfg.tmp_dir())?;
    let work = scratch.path();
    let pid = pack_id.to_owned();
    let fab = db::call(&state.pool, move |c| crate::fab::is_import(c, &pid)).await?;
    let mut sum = Summary::default();
    for (n, (id, path, hash)) in todo.iter().enumerate() {
        crate::activity::job_progress(jobs::UNREAL, Some(pack_id), n, todo.len(), "packages");
        // At the cache's limit, or with a disk nearly full, the job stops here and waits in the queue (see `room`).
        crate::room::check()?;
        let local = work.join(format!("{n}.uasset"));
        // A package whose file is missing, or that the reader trips over, is that one package failed: the rest of the
        // pack is still converted, and the pack carries on to its tagging.
        let converted = match state.blobs.download_to(hash, &local).await {
            Ok(()) => {
                let l = local.clone();
                crate::heavy::run("unreal", move || convert_file(&l)).await
            }
            Err(e) => Err(e),
        };
        tokio::fs::remove_file(&local).await.ok();
        let (outcome, mut origin) =
            converted.unwrap_or_else(|e| (Outcome::Failed(format!("{e:#}")), Origin::default()));
        let outcome = if fab && matches!(&outcome, Outcome::Failed(_)) && editor_can_export(origin.class.as_deref()) {
            Outcome::NeedsEditor("native extraction failed; try the Unreal worker".into())
        } else {
            outcome
        };
        let class = origin.class.clone();
        let id2 = id.clone();
        match outcome {
            Outcome::Converted { file, notes } => {
                let blob = state.blobs.put_bytes(file.bytes, AssetKind::from_ext(file.ext)).await?;
                origin.notes = notes;
                origin.converter = native_converter(file.how);
                let ext = file.ext;
                let replaced = db::call(&state.pool, move |c| {
                    let tx = db::transaction(c, "extract::convert_pack")?;
                    let r = replace_asset(&tx, &id2, &blob, ext, &origin, !req.discard_originals)?;
                    tx.commit()?;
                    Ok(r)
                })
                .await?;
                if replaced {
                    sum.converted += 1;
                } else {
                    sum.merged += 1;
                }
            }
            Outcome::Unsupported(why) if req.drop_unsupported => {
                tracing::info!(asset = %path, reason = %why, "dropping package with no common format");
                db::call(&state.pool, move |c| {
                    // A watched folder still has the file: remember it's dropped, or the next rescan adds it back.
                    db::skip_on_rescan(c, &id2)?;
                    Ok(c.execute("DELETE FROM assets WHERE id = ?1", [&id2])?)
                })
                .await?;
                sum.dropped += 1;
            }
            other => {
                let (status, why) = match other {
                    Outcome::NeedsEditor(w) => {
                        sum.needs_editor += 1;
                        ("needs_editor", w)
                    }
                    Outcome::Unsupported(w) => {
                        sum.unsupported += 1;
                        ("unsupported", w)
                    }
                    Outcome::Failed(w) => {
                        sum.failed += 1;
                        tracing::warn!(asset = %path, error = %w, "Unreal conversion failed");
                        ("failed", w)
                    }
                    Outcome::Converted { .. } => unreachable!("handled above"),
                };
                db::call(&state.pool, move |c| set_status(c, &id2, status, class.as_deref(), &why)).await?;
            }
        }
    }
    drop(scratch);
    let pid = pack_id.to_owned();
    if db::call(&state.pool, move |c| crate::fab::finish_pack(c, &pid)).await? {
        jobs::gc_of(state, before).await?;
        return Ok(sum);
    }
    if released > 0 || sum.dropped > 0 {
        let (n, bytes) = jobs::gc_of(state, before).await?;
        tracing::info!(released, blobs = n, bytes, "discarded kept originals");
    }
    let changed = fab || sum.converted + sum.merged + sum.dropped > 0;
    // What Unreal packages became may be what a conversion rule converts; that job reads the pack again after.
    let then = crate::reformat::Request { then_llm: req.then_llm, changed };
    let (s, pid) = (std::sync::Arc::clone(state), pack_id.to_owned());
    if !db::call(&state.pool, move |c| crate::reformat::maybe_enqueue(&s, c, &pid, then)).await? {
        after_changes(state, pack_id, changed, req.then_llm).await?;
    }
    tracing::info!(pack = pack_id, ?sum, "Unreal conversion finished");
    Ok(sum)
}

/// Re-analyze the pack (new kinds, thumbnails, tags, links) and free discarded originals. With `then_llm`, the
/// ingest pipeline continues from here.
pub(crate) async fn after_changes(
    state: &AppState,
    pack_id: &str,
    changed: bool,
    then_llm: Option<bool>,
) -> Result<()> {
    let pid = pack_id.to_owned();
    if !changed {
        if let Some(llm) = then_llm {
            let s = std::sync::Arc::clone(state);
            db::call(&state.pool, move |c| crate::ingest::finish_rules_stage(&s, c, &pid, llm)).await?;
        }
        return Ok(());
    }
    db::call(&state.pool, move |c| {
        db::enqueue_retag(c, &pid, then_llm.unwrap_or(false))?;
        Ok(())
    })
    .await?;
    state.wake.notify_one();
    let pid = pack_id.to_owned();
    let theirs = db::call(&state.pool, move |c| jobs::pack_blobs(c, &pid)).await?;
    let (n, bytes) = jobs::gc_of(state, theirs).await?;
    if n > 0 {
        tracing::info!(blobs = n, bytes, "freed discarded originals");
    }
    Ok(())
}

/// Per-pack status for the portal: how many packages are converted, waiting for the editor, or unsupported.
pub(crate) fn pack_status(conn: &Connection, pack_id: &str) -> Result<UnrealPackStatus> {
    let one = |sql: &str| -> Result<i64> { Ok(conn.query_row(sql, [pack_id], |r| r.get(0))?) };
    let mut s = UnrealPackStatus {
        packages: count_packages(conn, pack_id)?,
        converted: one("SELECT COUNT(*) FROM asset_origin o JOIN assets a ON a.id = o.asset_id WHERE a.pack_id = ?1")?,
        originals_kept: one("SELECT COUNT(*) FROM asset_origin o JOIN assets a ON a.id = o.asset_id
             WHERE a.pack_id = ?1 AND o.blob_hash IS NOT NULL")?,
        ..UnrealPackStatus::default()
    };
    let mut stmt = conn.prepare(
        "SELECT u.status, COUNT(*) FROM unreal_status u JOIN assets a ON a.id = u.asset_id WHERE a.pack_id = ?1
         GROUP BY u.status",
    )?;
    let mut counted = 0;
    for row in stmt.query_map([pack_id], |r| Ok((r.get::<_, String>(0)?, r.get::<_, i64>(1)?)))? {
        let (status, n) = row?;
        counted += n;
        match status.as_str() {
            "needs_editor" => s.needs_editor = n,
            "unsupported" => s.unsupported = n,
            _ => s.failed += n,
        }
    }
    s.pending = s.packages - counted;
    let mut stmt = conn.prepare(
        "SELECT COALESCE(u.class, '?') || ': ' || u.reason, COUNT(*) AS n FROM unreal_status u
         JOIN assets a ON a.id = u.asset_id WHERE a.pack_id = ?1 GROUP BY 1 ORDER BY n DESC LIMIT 12",
    )?;
    s.reasons = stmt.query_map([pack_id], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
    Ok(s)
}

/// Packages of a pack's UEFN copy still said to need Unreal Editor, said of them before the copy was left alone (see
/// `UefnCopies`), are forgotten, as `convert_pack` forgets them: once a run of the server, before exports start.
/// Nothing else would: the worker leaves them out, so they waited for ever, and the export started again every minute
/// for them. They came from before 2.1.11, when a UEFN package and its Unreal Engine twin of the same name were one,
/// and from schema step 134, which tried failed animations again, UEFN copies' too.
pub(crate) async fn forget_uefn_copies(state: &AppState) -> Result<usize> {
    use std::sync::atomic::{AtomicBool, Ordering};
    static DONE: AtomicBool = AtomicBool::new(false);
    if DONE.swap(true, Ordering::SeqCst) {
        return Ok(0);
    }
    let forgot = forget_uefn_copies_now(state).await;
    // Tried again next time if it failed.
    if forgot.is_err() {
        DONE.store(false, Ordering::SeqCst);
    }
    forgot
}

async fn forget_uefn_copies_now(state: &AppState) -> Result<usize> {
    // Read first, without the write lock.
    let skipped = db::call(&state.pool, |c| uefn_copies_said_of(c)).await?;
    for share in skipped.chunks(500) {
        let share = share.to_vec();
        db::call(&state.pool, move |c| forget_status(c, &share)).await?;
    }
    if !skipped.is_empty() {
        tracing::info!(packages = skipped.len(), "forgot packages of UEFN copies that were waiting for Unreal Editor");
    }
    Ok(skipped.len())
}

/// The packages of UEFN copies something is said of, in packs with a package waiting for Unreal Editor.
fn uefn_copies_said_of(c: &Connection) -> Result<Vec<String>> {
    let packs: Vec<String> = c
        .prepare(
            "SELECT DISTINCT a.pack_id FROM unreal_status u JOIN assets a ON a.id = u.asset_id
              WHERE u.status = 'needs_editor'",
        )?
        .query_map([], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    let mut skipped = Vec::new();
    let mut stmt = c.prepare(
        "SELECT a.id, a.path, EXISTS (SELECT 1 FROM unreal_status u WHERE u.asset_id = a.id)
           FROM assets a WHERE a.pack_id = ?1",
    )?;
    for pack in &packs {
        let files: Vec<(String, String, bool)> =
            stmt.query_map([pack], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.collect::<rusqlite::Result<_>>()?;
        let uefn = hoard_core::UefnCopies::of(files.iter().map(|(_, path, _)| path.as_str()));
        skipped.extend(files.into_iter().filter(|(_, path, said)| *said && uefn.skips(path)).map(|(id, ..)| id));
    }
    Ok(skipped)
}

fn forget_status(c: &Connection, ids: &[String]) -> Result<()> {
    let tx = db::transaction(c, "extract::forget_uefn_copies")?;
    for id in ids {
        tx.prepare_cached("DELETE FROM unreal_status WHERE asset_id = ?1")?.execute([id])?;
    }
    tx.commit()?;
    Ok(())
}

/// Work for `hoard unreal-worker`: packages that need Unreal Editor, in pack order.
pub(crate) fn pending(conn: &Connection, limit: u32, offset: u32) -> Result<Vec<PendingPackage>> {
    let mut stmt = conn.prepare(
        "SELECT a.id, a.pack_id, a.path, u.class, u.reason FROM unreal_status u JOIN assets a ON a.id = u.asset_id
         WHERE u.status = 'needs_editor' AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = a.pack_id AND j.kind IN ('ingest', 'unreal_convert') AND j.status IN ('queued', 'running')) ORDER BY a.pack_id, a.path LIMIT ?1 OFFSET ?2",
    )?;
    let rows = stmt
        .query_map([limit, offset], |r| {
            Ok(PendingPackage {
                asset_id: r.get(0)?,
                pack_id: r.get(1)?,
                path: r.get(2)?,
                class: r.get(3)?,
                reason: r.get(4)?,
            })
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(rows)
}

/// What a converted asset came from, for the asset detail view.
pub(crate) fn origin_of(conn: &Connection, asset_id: &str) -> Result<Option<AssetOrigin>> {
    Ok(conn
        .query_row(
            &format!(
                "SELECT o.path, o.ext, o.blob_hash IS NOT NULL OR ({}), o.class, o.engine, o.dependencies, o.method,
                        o.notes, o.converted_at
                   FROM asset_origin o JOIN assets a ON a.id = o.asset_id WHERE o.asset_id = ?1",
                crate::reformat::REBUILDS
            ),
            [asset_id],
            |r| {
                let deps: String = r.get(5)?;
                Ok(AssetOrigin {
                    path: r.get(0)?,
                    ext: r.get(1)?,
                    original_kept: r.get(2)?,
                    class: r.get(3)?,
                    engine: r.get(4)?,
                    dependencies: serde_json::from_str(&deps).unwrap_or_default(),
                    method: r.get(6)?,
                    notes: r.get::<_, Option<String>>(7)?.filter(|n| !n.is_empty()),
                    converted_at: r.get(8)?,
                    kept_until: None,
                })
            },
        )
        .optional()?)
}

/// Unreal conversion status of one asset still in package form.
pub(crate) fn status_of(conn: &Connection, asset_id: &str) -> Result<Option<UnrealStatus>> {
    Ok(conn
        .query_row("SELECT status, class, reason FROM unreal_status WHERE asset_id = ?1", [asset_id], |r| {
            Ok(UnrealStatus { status: r.get(0)?, class: r.get(1)?, reason: r.get(2)? })
        })
        .optional()?)
}

/// Package facts carried onto a converted asset when the pack is retagged.
#[derive(Debug, Clone, Default)]
pub(crate) struct OriginFacts {
    pub(crate) path: String,
    pub(crate) class: Option<String>,
    pub(crate) engine: Option<String>,
    pub(crate) dependencies: Vec<String>,
    pub(crate) texture: Option<TextureSettings>,
}

/// What's kept of how a material's package is wired: what feeds each of a `Material`'s inputs
/// ([`hoard_unreal::graph::Inputs`]), or the switches a `MaterialInstanceConstant` sets, by name.
fn wiring(data: &[u8], pkg: &hoard_unreal::Package) -> Option<Value> {
    use hoard_unreal::graph::{instance_switches, material_inputs};
    material_inputs(data, pkg).map(|i| json!(i)).or_else(|| instance_switches(data, pkg).map(|s| json!(s)))
}

/// Read the settings of the pack's textures and the wiring of its materials, where they were converted before Hoard kept
/// those, or by Unreal Editor, from the packages they came from, where those are kept. One that can't be read is marked
/// so, and not read again.
pub(crate) fn read_unreal_settings(
    state: &AppState,
    rt: &tokio::runtime::Handle,
    conn: &Connection,
    pack_id: &str,
) -> Result<()> {
    let todo: Vec<(String, String, bool)> = conn
        .prepare(
            "SELECT o.asset_id, o.blob_hash, o.class <> 'Texture2D' FROM asset_origin o JOIN assets a ON a.id = o.asset_id
               JOIN blobs b ON b.hash = o.blob_hash
              WHERE a.pack_id = ?1 AND o.ext = 'uasset' AND b.size <= ?2
                AND (o.class = 'Texture2D' AND o.texture IS NULL
                     OR o.class IN ('Material', 'MaterialInstanceConstant') AND o.material IS NULL)",
        )?
        .query_map(params![pack_id, MAX_READ as i64], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?
        .collect::<rusqlite::Result<_>>()?;
    for (id, hash, material) in todo {
        let data = match rt.block_on(state.blobs.read_all(&hash)) {
            Ok(d) => d,
            // Its storage may be away: tried again when the pack is next read.
            Err(e) => {
                tracing::debug!(asset = %id, error = %format!("{e:#}"), "Unreal settings not read");
                continue;
            }
        };
        let pkg = hoard_unreal::parse(&data).ok();
        let (sql, read) = if material {
            let read = pkg.and_then(|pkg| wiring(&data, &pkg)).unwrap_or(json!(false));
            ("UPDATE asset_origin SET material = ?2 WHERE asset_id = ?1", read)
        } else {
            let settings = pkg.and_then(|pkg| convert::texture_settings(&data, &pkg));
            ("UPDATE asset_origin SET texture = ?2 WHERE asset_id = ?1", settings.map_or(json!({}), |s| json!(s)))
        };
        conn.prepare_cached(sql)?.execute(params![id, read.to_string()])?;
    }
    Ok(())
}

/// Origins for a pack, keyed by asset id.
pub(crate) fn pack_origins(conn: &Connection, pack_id: &str) -> Result<HashMap<String, OriginFacts>> {
    let mut stmt = conn.prepare(
        "SELECT o.asset_id, o.path, o.class, o.engine, o.dependencies, o.texture FROM asset_origin o
         JOIN assets a ON a.id = o.asset_id WHERE a.pack_id = ?1",
    )?;
    let rows = stmt
        .query_map([pack_id], |r| {
            let deps: String = r.get(4)?;
            let facts = OriginFacts {
                path: r.get(1)?,
                class: r.get(2)?,
                engine: r.get(3)?,
                dependencies: serde_json::from_str(&deps).unwrap_or_default(),
                texture: r.get::<_, Option<String>>(5)?.and_then(|t| serde_json::from_str(&t).ok()),
            };
            Ok((r.get::<_, String>(0)?, facts))
        })?
        .collect::<rusqlite::Result<_>>()?;
    Ok(rows)
}

#[cfg(test)]
mod tests {
    use super::*;

    type Row = (Option<String>, Option<String>, String, String);

    /// A UEFN copy's packages left waiting for the editor from before it was left alone are forgotten; the Unreal
    /// Engine ones, and a pack that's only a UEFN copy, keep theirs.
    #[test]
    fn uefn_copies_waiting_for_the_editor_are_forgotten() {
        let c = db::test_library();
        c.execute_batch(
            "INSERT INTO packs(id,name,status,source,created_at) VALUES ('p','Kit','ready','test','x'), ('q','Alone','ready','test','x');
             INSERT INTO blobs(hash,size,created_at) VALUES ('h',1,'x');",
        )
        .unwrap();
        let files = [
            ("ue", "p", "UE_5.8/Content/Kit/SM_Chair.uasset", Some("needs_editor")),
            ("proj", "p", "uefn/Kit/Kit.uefnproject", None),
            ("copy", "p", "uefn/Kit/Content/Kit/SM_Chair.uasset", Some("needs_editor")),
            ("failed", "p", "uefn/Kit/Content/Kit/A_Walk.uasset", Some("failed")),
            ("lone-proj", "q", "Kit/Kit.uefnproject", None),
            ("lone", "q", "Kit/Content/Kit/SM_Chair.uasset", Some("needs_editor")),
        ];
        for (id, pack, path, status) in files {
            c.execute(
                "INSERT INTO assets(id,pack_id,blob_hash,path,name,ext,kind,created_at,updated_at)
                 VALUES (?1,?2,'h',?3,?1,'uasset','model','x','x')",
                params![id, pack, path],
            )
            .unwrap();
            if let Some(status) = status {
                c.execute("INSERT INTO unreal_status(asset_id,status,updated_at) VALUES (?1,?2,'x')", [id, status])
                    .unwrap();
            }
        }
        let mut skipped = uefn_copies_said_of(&c).unwrap();
        skipped.sort();
        assert_eq!(skipped, ["copy", "failed"]);
        forget_status(&c, &skipped).unwrap();
        let left: Vec<String> = c
            .prepare("SELECT asset_id FROM unreal_status ORDER BY asset_id")
            .unwrap()
            .query_map([], |r| r.get(0))
            .unwrap()
            .collect::<rusqlite::Result<_>>()
            .unwrap();
        assert_eq!(left, ["lone", "ue"]);
        assert_eq!(uefn_copies_said_of(&c).unwrap(), Vec::<String>::new());
    }

    fn origin_row(c: &Connection) -> Row {
        c.query_row("SELECT blob_hash, orig_hash, converter, path FROM asset_origin WHERE asset_id = 't'", [], |r| {
            Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?))
        })
        .unwrap()
    }

    /// A file converted again to the same type keeps its name, and one the same as before isn't its own copy.
    #[test]
    fn a_file_converted_again_keeps_its_name() {
        let conn = db::test_library();
        conn.execute_batch(
            "INSERT INTO packs (id, name, status, created_at) VALUES ('p', 'Rooms', 'ready', 'x');
             INSERT INTO blobs (hash, size, created_at) VALUES ('pkg', 1, 'x');
             INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, meta, created_at, updated_at) VALUES
               ('t', 'p', 'pkg', 'WAVS/SW_Room.uasset', 'SW_Room', 'uasset', 'audio', '{}', 'x', 'x');",
        )
        .unwrap();
        let origin = Origin { method: "editor", ..Origin::default() };
        let put = |hash: &str| {
            let tx = db::transaction(&conn, "extract::a_file_converted_again_keeps_its_name").unwrap();
            let blob = StoredBlob { hash: hash.into(), size: 2 };
            assert!(replace_asset(&tx, "t", &blob, "wav", &origin, true).unwrap());
            tx.commit().unwrap();
            conn.query_row("SELECT path || ' ' || blob_hash FROM assets", [], |r| r.get::<_, String>(0)).unwrap()
        };
        assert_eq!(put("noise"), "WAVS/SW_Room.wav noise");
        assert_eq!(put("sound"), "WAVS/SW_Room.wav sound");
        assert_eq!(put("sound"), "WAVS/SW_Room.wav sound");
        // One that was given another name gets its own back once that's free.
        conn.execute("UPDATE assets SET path = 'WAVS/SW_Room.unreal.wav'", []).unwrap();
        assert_eq!(put("sound"), "WAVS/SW_Room.wav sound");
    }

    /// What a converted file came from, and what made it, outlive the original and a second conversion.
    #[test]
    fn where_a_file_came_from_outlives_the_original() {
        let conn = db::test_library();
        conn.execute_batch(
            "INSERT INTO packs (id, name, status, created_at) VALUES ('p', 'Props', 'ready', 'x');
             INSERT INTO blobs (hash, size, created_at) VALUES ('pkg', 1, 'x');
             INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, meta, created_at, updated_at) VALUES
               ('t', 'p', 'pkg', 'T_Jar.uasset', 'T_Jar', 'uasset', 'texture', '{}', 'x', 'x');",
        )
        .unwrap();
        let made = native_converter("PNG source, red and blue put right");
        let origin = Origin {
            class: Some("Texture2D".into()),
            method: "native",
            converter: made.clone(),
            texture: Some(TextureSettings { srgb: false, flip_green: true }),
            ..Origin::default()
        };
        let tx = db::transaction(&conn, "extract::where_a_file_came_from_outlives_the_original").unwrap();
        assert!(replace_asset(&tx, "t", &StoredBlob { hash: "png".into(), size: 2 }, "png", &origin, false).unwrap());
        tx.commit().unwrap();
        let (kept, orig, by, path) = origin_row(&conn);
        assert_eq!(kept, None, "the package is discarded");
        assert_eq!(orig.as_deref(), Some("pkg"), "but what it was is remembered");
        assert_eq!(by, format!("hoard-unreal r{}: PNG source, red and blue put right", convert::REVISION));
        assert_eq!(path, "T_Jar.uasset");
        let from: String = conn
            .query_row("SELECT json_extract(meta, '$.converted_from') FROM assets WHERE id = 't'", [], |r| r.get(0))
            .unwrap();
        assert_eq!(from, "T_Jar.uasset", "the editor's worker finds the original before the file is read again");

        // Converted again: the package is still what it came from, and both steps are told.
        let tx = db::transaction(&conn, "extract::where_a_file_came_from_outlives_the_original").unwrap();
        let again = Origin { method: "rule", ..Origin::default() };
        replace_asset(&tx, "t", &StoredBlob { hash: "jpg".into(), size: 3 }, "jpg", &again, true).unwrap();
        tx.commit().unwrap();
        let (kept, orig, by, path) = origin_row(&conn);
        assert_eq!(kept, None);
        assert_eq!(orig.as_deref(), Some("pkg"));
        assert_eq!(by, format!("{made}; then hoard {} rule", env!("CARGO_PKG_VERSION")));
        assert_eq!(path, "T_Jar.uasset");
        let facts = pack_origins(&conn, "p").unwrap();
        assert_eq!(facts["t"].texture, Some(TextureSettings { srgb: false, flip_green: true }), "its settings stay");
    }
}
