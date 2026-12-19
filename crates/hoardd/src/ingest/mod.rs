//! Pack ingest: staging dir -> unpacked files -> analyzed + tagged -> blobs + DB rows.
//!
//! Runs on a blocking thread (see `jobs`). Storage calls are async, so they go through `rt.block_on`.

mod rules;
mod store;
mod unpack;

use std::collections::{HashMap, HashSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};

use anyhow::{Context, Result};
use hoard_core::{AssetKind, PackStatus, TagSource};
use rusqlite::{OptionalExtension, params};
use tokio::runtime::Handle;

use crate::AppState;
use crate::analyze::{self, Analysis};
use crate::blobs::{BlobStore, StoredBlob};
use crate::db;
use crate::tagger::{self, TagSet};
use crate::{context, convert, issues, links};
use rules::{
    MapSets, UnityMeta, apply_pack_rules, could_be_texture, detect_pack_license, harvest_unity_meta, license_in,
};
use store::{Previews, insert_asset, insert_blob, save_readme, store_derivative, upload_all, write_tags};
use unpack::{Budget, expand_archives, find_root, kept, listed, optioned_models, pack_gltfs, rel_of};
pub(crate) use unpack::{IGNORE_FILE, is_junk, pack_rels, safe_rel_path};

/// Threads for per-file work: every core, up to 8.
fn workers() -> usize {
    cores().min(8)
}

fn cores() -> usize {
    std::thread::available_parallelism().map_or(2, std::num::NonZero::get)
}

/// Files analyzed at once across every pack ingesting, however many are: every core but one, which is left for
/// requests, the database and the machine's other programs (heavy work runs at a lower priority too, but a core kept
/// free keeps the portal quick even on a small machine importing hundreds of packs).
fn analysis_slots() -> usize {
    cores().saturating_sub(1).clamp(1, 12)
}

/// The slots [`analysis_slots`] counts: how many are taken, and a wakeup for a worker waiting for one.
static ANALYZING: (std::sync::Mutex<usize>, std::sync::Condvar) = (std::sync::Mutex::new(0), std::sync::Condvar::new());

/// One of the [`analysis_slots`], held while a file is analyzed.
struct Slot;

impl Slot {
    fn take() -> Self {
        let (taken, freed) = &ANALYZING;
        let mut n = taken.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        while *n >= analysis_slots() {
            n = freed.wait(n).unwrap_or_else(std::sync::PoisonError::into_inner);
        }
        *n += 1;
        Self
    }
}

impl Drop for Slot {
    fn drop(&mut self) {
        let (taken, freed) = &ANALYZING;
        *taken.lock().unwrap_or_else(std::sync::PoisonError::into_inner) -= 1;
        freed.notify_one();
    }
}

/// One file moving through analysis.
#[derive(Debug)]
pub(crate) struct Item {
    pub(crate) asset_id: Option<String>,
    pub(crate) rel: String,
    pub(crate) ext: String,
    pub(crate) kind: AssetKind,
    pub(crate) local: PathBuf,
    pub(crate) blob: StoredBlob,
    pub(crate) analysis: Analysis,
    pub(crate) tags: TagSet,
    pub(crate) category: String,
    /// References to other files in the pack, resolved into links after insert.
    pub(crate) refs: Vec<links::Ref>,
}

pub(crate) fn ext_of(rel: &str) -> String {
    let file = rel.rsplit('/').next().unwrap_or(rel);
    file.rsplit_once('.').map_or_default(|(_, e)| e.to_lowercase())
}

fn stem_of(rel: &str) -> &str {
    let file = rel.rsplit('/').next().unwrap_or(rel);
    file.rsplit_once('.').map_or(file, |(s, _)| s)
}

/// Hash + analyze + rule-tag one local file. `root` holds it at `rel`, with the pack's other files around it (or
/// those it depends on), where a model's textures are found.
pub(crate) fn analyze_one(local: PathBuf, root: &Path, rel: String, blob: Option<StoredBlob>) -> Result<Item> {
    let blob = match blob {
        Some(b) => b,
        None => BlobStore::hash_file(&local)?,
    };
    let ext = ext_of(&rel);
    let kind = analyze::detect_kind(&local, &ext);
    let analysis = analyze::analyze(&local, root, kind, &ext);
    let kind = analysis.kind.unwrap_or(kind);
    let mut tags = TagSet::default();
    tags.add(&format!("kind:{}", kind.as_str()), TagSource::Meta, 1.0);
    tagger::vocab_tags(&rel, kind, &mut tags);
    tagger::aside_tags(&rel, &mut tags);
    tagger::meta_tags(kind, &ext, &analysis.meta, &mut tags);
    let refs = links::extract_refs(&local, &ext);
    Ok(Item { asset_id: None, rel, ext, kind, local, blob, analysis, tags, category: String::new(), refs })
}

/// A converted asset keeps its package's facts: class and engine (and so its `unreal`/`ue:*` tags), and the
/// package's dependencies as links.
fn carry_origin(item: &mut Item, o: &crate::extract::OriginFacts) {
    let m = &mut item.analysis.meta;
    m.insert("converted_from".into(), serde_json::json!(o.path));
    if let Some(class) = &o.class {
        m.entry("ue_class").or_insert_with(|| serde_json::json!(class));
    }
    if let Some(engine) = &o.engine {
        m.entry("ue_engine").or_insert_with(|| serde_json::json!(engine));
    }
    if let Some(t) = o.texture {
        m.insert("ue_srgb".into(), serde_json::json!(t.srgb));
        m.insert("ue_flip_green".into(), serde_json::json!(t.flip_green));
    }
    if !o.dependencies.is_empty() {
        m.entry("ue_dependencies").or_insert_with(|| serde_json::json!(o.dependencies));
        item.refs
            .extend(o.dependencies.iter().map(|d| links::Ref { target: d.clone(), rel: hoard_core::LinkRel::Library }));
    }
    tagger::meta_tags(item.kind, &item.ext, &item.analysis.meta, &mut item.tags);
}

/// Files analyzed per database write: enough to batch the writes, few enough that a batch (thumbnails included)
/// is a few MB and its transaction holds the write lock only briefly.
const BATCH: usize = 128;

/// Run `make` over `jobs` on low-priority worker threads and hand the results to `flush` a batch at a time, with
/// how many jobs are done so far. The queue between them is bounded, so however big the pack, only about two
/// batches are ever in memory. A job that fails is skipped, and its file and why come back in the list returned;
/// a `flush` that fails stops the lot.
fn pipeline<J: Sync>(
    pack_id: &str,
    jobs: &[J],
    rel: impl Fn(&J) -> &str + Sync,
    make: impl Fn(&J) -> Result<Item> + Sync,
    mut flush: impl FnMut(Vec<Item>, usize) -> Result<()>,
) -> Result<Vec<(String, String)>> {
    let failed: std::sync::Mutex<Vec<(String, String)>> = std::sync::Mutex::default();
    let next = AtomicUsize::new(0);
    let done = AtomicUsize::new(0);
    let (tx, rx) = std::sync::mpsc::sync_channel::<Item>(BATCH);
    std::thread::scope(|s| {
        for _ in 0..workers() {
            let tx = tx.clone();
            let (next, done, make, rel, failed) = (&next, &done, &make, &rel, &failed);
            s.spawn(move || {
                crate::heavy::lower_priority();
                while let Some(job) = jobs.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let item = {
                        let _slot = Slot::take();
                        make(job)
                    };
                    let n = done.fetch_add(1, Ordering::Relaxed) + 1;
                    for kind in [crate::jobs::INGEST, crate::jobs::RETAG] {
                        crate::activity::job_progress(kind, Some(pack_id), n, jobs.len(), "files");
                    }
                    match item {
                        // The receiver is gone only when a flush failed: stop.
                        Ok(item) => {
                            if tx.send(item).is_err() {
                                break;
                            }
                        }
                        Err(e) => {
                            tracing::warn!(pack = pack_id, "skipped file: {e:#}");
                            let path = rel(job);
                            let msg = format!("{e:#}");
                            // The error names the file already, as its outermost context.
                            let msg = msg.strip_prefix(&format!("{path}: ")).map_or(msg.clone(), str::to_owned);
                            failed
                                .lock()
                                .unwrap_or_else(std::sync::PoisonError::into_inner)
                                .push((path.to_owned(), msg));
                        }
                    }
                }
            });
        }
        drop(tx);
        // Moved in here so an early return drops it, which stops the workers before the scope waits for them.
        let rx = rx;
        let mut batch = Vec::with_capacity(BATCH);
        for item in &rx {
            batch.push(item);
            if batch.len() == BATCH {
                flush(std::mem::replace(&mut batch, Vec::with_capacity(BATCH)), done.load(Ordering::Relaxed))?;
            }
        }
        if !batch.is_empty() {
            flush(batch, done.load(Ordering::Relaxed))?;
        }
        anyhow::Ok(())
    })?;
    Ok(failed.into_inner().unwrap_or_else(std::sync::PoisonError::into_inner))
}

/// Unpack an upload and add its files to the pack. Files are analyzed, stored and written a batch at a time, so
/// memory stays flat however many files a pack has, and the database is never locked for more than a moment.
///
/// A pack in a watched folder is read where it sits instead: nothing is unpacked, copied or cleaned up. Files the
/// pack already has (from an interrupted run, or a watched pack being rescanned) are skipped.
///
/// `from` is an upload going into a pack the library had already (see `uploads::complete`): its files are in that
/// upload's staging folder, and a file the pack has whose bytes changed replaces what the pack had.
pub(crate) fn ingest_pack(
    state: &AppState,
    rt: &Handle,
    pack_id: &str,
    auto_name: bool,
    from: Option<&str>,
) -> Result<()> {
    let mut conn = state.pool.get()?;
    let watched = crate::locations::watched_root(&conn, pack_id)?;
    let staging = state.cfg.staging_dir().join(from.unwrap_or(pack_id));
    match &watched {
        Some(root) => anyhow::ensure!(root.is_dir(), "{} can't be read", root.display()),
        None if !staging.is_dir() && from.is_none() && read_before_a_stop(&conn, pack_id)? => {
            // Stopped after its files were read and their upload let go: only what comes after is left.
            tracing::info!(pack = pack_id, "pack read before a stop; finishing it");
            after_reading(state, rt, &mut conn, pack_id, auto_name, None);
            return queue_what_comes_next(state, &conn, pack_id);
        }
        None => anyhow::ensure!(staging.is_dir(), "staging folder for pack {pack_id} is gone"),
    }
    db::set_pack_status(&conn, pack_id, PackStatus::Ingesting, None)?;
    // The file count isn't known until it's unpacked: no total shows as busy rather than stuck at 0 of 1.
    conn.execute("UPDATE packs SET files_total = 0, files_done = 0 WHERE id = ?1", [pack_id])?;
    // Files left out last time are tried again (a watched pack's are, at least: an upload's went with it).
    issues::clear(&conn, &[issues::FILE, issues::UNPACK], issues::At::pack(pack_id));

    let (root, wrapper_name) = if let Some(root) = &watched {
        (root.clone(), None)
    } else {
        let budget = Budget::new(state.settings.get().max_expand_mb.saturating_mul(1 << 20), pack_id);
        expand_archives(&staging, &budget, 0)?;
        let (root, wrapper) = find_root(&staging)?;
        for (file, why) in budget.unpack_failures.into_inner().unwrap_or_else(std::sync::PoisonError::into_inner) {
            let rel = rel_of(if file.starts_with(&root) { &root } else { &staging }, &file);
            issues::note(&conn, issues::UNPACK, issues::At::file(pack_id, &rel), &why);
        }
        (root, wrapper)
    };

    let mut files = listed(&root)?;
    let UnityMeta { guids, remaps } = harvest_unity_meta(&root, &files);
    let known = db::known_paths(&conn, pack_id)?;
    if watched.is_none() {
        let keep: HashSet<String> = known
            .iter()
            .cloned()
            .chain(guids.iter().map(|(path, _)| path.clone()))
            .chain(optioned_models(&root, &files))
            .collect();
        let n = pack_gltfs(&root, &files, &keep);
        if n > 0 {
            tracing::info!(pack = pack_id, models = n, "glTF models packed into GLB");
            files = listed(&root)?;
        }
    }
    files.retain(|f| kept(&root, f));
    if !state.settings.get().keep_unreal_cache {
        files.retain(|f| !unpack::is_unreal_cache(f));
    }
    files.sort();
    let license = detect_pack_license(&root, &files);
    let readme = context::read_readmes(&root, &files);
    let first = known.is_empty();
    let again = match from {
        _ if watched.is_some() || first => HashSet::new(),
        Some(_) => replace_changed(state, rt, &conn, pack_id, &root)?,
        // An import stopped partway: what the files it had read refer to went with it.
        None => asset_ids(&conn, pack_id)?,
    };
    files.retain(|f| !known.contains(&rel_of(&root, f)));
    drop(known);
    conn.execute(
        "UPDATE packs SET files_total = ?2, files_done = 0 WHERE id = ?1",
        params![pack_id, files.len() as i64],
    )?;
    if auto_name && let Some(name) = &wrapper_name {
        conn.execute("UPDATE packs SET name = ?2 WHERE id = ?1", params![pack_id, name])?;
    }

    let jobs: Vec<(PathBuf, String)> = files
        .into_iter()
        .map(|f| {
            let rel = rel_of(&root, &f);
            (f, rel)
        })
        .collect();
    let sets = MapSets::new(jobs.iter().map(|(_, rel)| rel.as_str()).filter(|rel| could_be_texture(rel)));

    // All that's kept of a file once its batch is written: its references, to link up at the end.
    let mut refs = HashMap::new();
    let facing = db::pack_facing(&conn, pack_id)?;
    let left_out = pipeline(
        pack_id,
        &jobs,
        |(_, rel)| rel,
        |(local, rel)| {
            crate::meshes::facing(facing, || analyze_one(local.clone(), &root, rel.clone(), None))
                .with_context(|| rel.clone())
        },
        |mut batch, done| {
            for it in &mut batch {
                apply_pack_rules(it, &sets, license);
            }
            let previews = upload_all(state, rt, &mut batch, watched.is_none())?;
            let now = db::now();
            let tx = db::transaction(&conn, "ingest::mod::ingest_pack")?;
            for (item, p) in batch.into_iter().zip(previews) {
                insert_asset(&tx, pack_id, item, p, &now, &mut refs)?;
            }
            tx.execute("UPDATE packs SET files_done = ?2 WHERE id = ?1", params![pack_id, done as i64])?;
            tx.commit()?;
            Ok(())
        },
    )?;
    drop(jobs);
    for (rel, why) in &left_out {
        issues::note(&conn, issues::FILE, issues::At::file(pack_id, rel), why);
    }
    if watched.is_none() && first {
        came_to_something(&conn, pack_id, &staging, &left_out)?;
    }

    let tx = db::transaction(&conn, "ingest::mod::ingest_pack")?;
    if let Some(l) = license {
        tx.execute("UPDATE packs SET license = ?2 WHERE id = ?1", params![pack_id, l])?;
    }
    if let Some(text) = &readme {
        save_readme(&tx, pack_id, text)?;
    }
    // (Each prepared once: a Unity pack has a GUID for every file.)
    let mut guid =
        tx.prepare("INSERT INTO unity_guids (pack_id, guid, path) VALUES (?1, ?2, ?3) ON CONFLICT DO NOTHING")?;
    for (path, g) in &guids {
        guid.execute(params![pack_id, g, path])?;
    }
    let mut unmap = tx.prepare("DELETE FROM unity_remaps WHERE pack_id = ?1 AND path = ?2")?;
    for (path, _) in &guids {
        unmap.execute(params![pack_id, path])?;
    }
    let mut remap = tx.prepare(
        "INSERT INTO unity_remaps (pack_id, path, slot, guid) VALUES (?1, ?2, ?3, ?4) ON CONFLICT DO NOTHING",
    )?;
    for (path, slot, g) in &remaps {
        remap.execute(params![pack_id, path, slot, g])?;
    }
    drop((guid, unmap, remap));
    tx.execute("UPDATE packs SET files_done = files_total WHERE id = ?1", [pack_id])?;
    tx.commit()?;
    let n_links = links::link_pack(&conn, pack_id, &refs)?;
    let n_families = links::assign_families(&conn, pack_id)?;
    tracing::info!(pack = pack_id, links = n_links, families = n_families, "pack ingested");
    if !again.is_empty() {
        tracing::info!(pack = pack_id, files = again.len(), "files changed, or read before a stop, read again");
        retag_pack(state, rt, pack_id, Some(&again))?;
    }
    after_reading(state, rt, &mut conn, pack_id, auto_name, wrapper_name);

    if watched.is_none() {
        fs::remove_dir_all(&staging).ok();
    } else if !first {
        // A rescan that found a few new files: they're tagged by the rules; the pack's conversions and AI tagging
        // aren't run over the whole pack again.
        db::set_pack_status(&conn, pack_id, PackStatus::Ready, None)?;
        return Ok(());
    }
    queue_what_comes_next(state, &conn, pack_id)
}

/// Whether an upload's files were all read, and the pack holds them: its upload goes once they are, so a stop after
/// that leaves nothing to read again.
fn read_before_a_stop(conn: &rusqlite::Connection, pack_id: &str) -> Result<bool> {
    Ok(conn
        .query_row(
            "SELECT files_total > 0 AND files_done = files_total
                    AND EXISTS (SELECT 1 FROM assets WHERE pack_id = ?1)
               FROM packs WHERE id = ?1",
            [pack_id],
            |r| r.get(0),
        )
        .optional()?
        .unwrap_or(false))
}

/// What a pack's files are read for once they're all in: its materials, animations and store files.
fn after_reading(
    state: &AppState,
    rt: &Handle,
    conn: &mut rusqlite::Connection,
    pack_id: &str,
    auto_name: bool,
    wrapper_name: Option<String>,
) {
    // Materials first: they say which characters are dressed, and so which its animations are drawn on.
    crate::materials::detect_logged(state, rt, conn, pack_id);
    animations_in(state, rt, pack_id);
    read_pack_files(state, rt, pack_id, auto_name, wrapper_name);
}

/// Queue what a read pack goes through next: its conversions, or else its rules.
fn queue_what_comes_next(state: &AppState, conn: &rusqlite::Connection, pack_id: &str) -> Result<()> {
    convert::maybe_enqueue(state, conn, pack_id)?;
    if crate::extract::maybe_enqueue(state, conn, pack_id)? {
        // The conversion job retags what it converted and carries on from there.
        db::set_pack_status(conn, pack_id, PackStatus::Analyzing, None)?;
        return Ok(());
    }
    let then = crate::reformat::Request { then_llm: Some(true), changed: false };
    if crate::reformat::maybe_enqueue(state, conn, pack_id, then)? {
        // So does converting what the conversion rules match.
        db::set_pack_status(conn, pack_id, PackStatus::Analyzing, None)?;
        return Ok(());
    }
    finish_rules_stage(state, conn, pack_id, true)
}

/// An upload that came to nothing is said to have (and its staging folder goes), not shown as a ready pack with
/// nothing in it.
fn came_to_something(
    conn: &rusqlite::Connection,
    pack_id: &str,
    staging: &Path,
    left_out: &[(String, String)],
) -> Result<()> {
    let assets: i64 = conn.query_row("SELECT count(*) FROM assets WHERE pack_id = ?1", [pack_id], |r| r.get(0))?;
    if assets > 0 {
        return Ok(());
    }
    fs::remove_dir_all(staging).ok();
    match left_out.first() {
        Some((rel, why)) => {
            anyhow::bail!("nothing in the upload could be read: {} files were left out ({rel}: {why})", left_out.len())
        }
        None => anyhow::bail!("the upload had no files Hoard keeps"),
    }
}

fn asset_ids(conn: &rusqlite::Connection, pack_id: &str) -> Result<HashSet<String>> {
    let mut stmt = conn.prepare("SELECT id FROM assets WHERE pack_id = ?1")?;
    Ok(stmt.query_map([pack_id], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?)
}

/// The pack's files that an upload going into it has with different bytes: each one's asset takes the new file (stored
/// now), its previews and conversions go, and it's read again (see `retag_pack`). Like a watched file changed where it
/// sits (`scan::changed_in_place`), only files kept as they are count, not what was made from them.
fn replace_changed(
    state: &AppState,
    rt: &Handle,
    conn: &rusqlite::Connection,
    pack_id: &str,
    root: &Path,
) -> Result<HashSet<String>> {
    let assets: Vec<(String, String, String)> = {
        let mut stmt = conn.prepare(&format!(
            "SELECT a.id, a.path, a.blob_hash FROM assets a
              WHERE a.pack_id = ?1 AND NOT {} AND NOT {} AND NOT {}
                AND NOT EXISTS (SELECT 1 FROM asset_origin o WHERE o.asset_id = a.id)",
            crate::materials::IS_MATERIAL,
            crate::takes::IS_TAKE,
            crate::songs::IS_SONG
        ))?;
        stmt.query_map([pack_id], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)))?.collect::<rusqlite::Result<_>>()?
    };
    let mut changed = HashSet::new();
    for (id, rel, hash) in assets {
        let Some(safe) = safe_rel_path(&rel) else { continue };
        let file = root.join(safe);
        if !file.is_file() {
            continue;
        }
        let blob = BlobStore::hash_file(&file).with_context(|| rel.clone())?;
        if blob.hash == hash {
            continue;
        }
        let ext = rel.rsplit_once('.').map_or("", |(_, e)| e).to_ascii_lowercase();
        rt.block_on(state.blobs.put_file(&file, &blob, AssetKind::from_ext(&ext))).with_context(|| rel.clone())?;
        let now = db::now();
        conn.execute(
            "INSERT INTO blobs (hash, size, created_at) VALUES (?1, ?2, ?3) ON CONFLICT (hash) DO NOTHING",
            params![blob.hash, blob.size as i64, now],
        )?;
        conn.execute(
            "UPDATE assets SET blob_hash = ?2, thumb_hash = NULL, thumb_source = NULL, updated_at = ?3 WHERE id = ?1",
            params![id, blob.hash, now],
        )?;
        conn.execute("DELETE FROM derivatives WHERE asset_id = ?1", [&id])?;
        changed.insert(id);
    }
    Ok(changed)
}

/// After rule tagging: either hand off to the LLM or mark the pack ready.
pub(crate) fn finish_rules_stage(
    state: &AppState,
    conn: &rusqlite::Connection,
    pack_id: &str,
    want_llm: bool,
) -> Result<()> {
    if want_llm && state.settings.get().llm_enabled() {
        db::set_pack_status(conn, pack_id, PackStatus::Analyzing, None)?;
        db::enqueue_once(conn, "llm_tag", Some(pack_id), &serde_json::json!({}))?;
        state.wake.notify_one();
    } else {
        db::set_pack_status(conn, pack_id, PackStatus::Ready, None)?;
    }
    Ok(())
}

/// Re-run the offline tagger over an existing pack (after vocabulary improvements, say).
/// Replaces `rule`/`meta` tags; leaves `human` and `llm` tags alone. Like ingest, it works a batch at a time:
/// each file is fetched, analyzed, written and deleted again before the queue moves far past it.
/// Fetch the files a model depends on (its MTL, its textures, its buffers) into `dir`, at their places in the pack.
fn fetch_dependencies(state: &AppState, rt: &Handle, id: &str, dir: &Path) -> Result<()> {
    let deps = {
        let conn = state.pool.get()?;
        let ids = db::dependency_closure(&conn, id, false)?;
        db::bundle_files(&conn, &ids)?
    };
    for f in deps.iter().filter(|f| f.id != id) {
        let Some(p) = safe_rel_path(&f.path) else { continue };
        let dest = dir.join(p);
        if let Some(parent) = dest.parent() {
            fs::create_dir_all(parent)?;
        }
        rt.block_on(state.blobs.download_to(&f.hash, &dest)).with_context(|| f.path.clone())?;
    }
    Ok(())
}

/// The license named by these stored license files, fetched into `work` to be read.
fn license_of<'a>(
    state: &AppState,
    rt: &Handle,
    work: &Path,
    hashes: impl Iterator<Item = &'a str>,
) -> Result<Option<&'static str>> {
    let mut texts = Vec::new();
    for (n, hash) in hashes.enumerate() {
        let local = work.join(format!("license-{n}.txt"));
        rt.block_on(state.blobs.download_to(hash, &local))?;
        texts.push(local);
    }
    let found = license_in(&texts);
    for t in &texts {
        fs::remove_file(t).ok();
    }
    Ok(found)
}

/// Whether an asset still has the file that was read. If it was swapped since (or the asset is gone), what was read
/// isn't about the new one, which is read by itself.
fn still_has(conn: &rusqlite::Connection, id: &str, hash: &str) -> Result<bool> {
    Ok(conn
        .prepare_cached("SELECT EXISTS (SELECT 1 FROM assets WHERE id = ?1 AND blob_hash = ?2)")?
        .query_row([id, hash], |r| r.get(0))?)
}

/// Take off the tags that reading an asset's file gave it. A reviewed asset keeps the rule tags it was reviewed with.
fn forget_read_tags(conn: &rusqlite::Connection, id: &str) -> Result<()> {
    conn.prepare_cached(
        "DELETE FROM asset_tags WHERE asset_id = ?1 AND (source = 'meta' OR source = 'rule' AND NOT EXISTS
           (SELECT 1 FROM assets WHERE id = ?1 AND reviewed_at IS NOT NULL))",
    )?
    .execute([id])?;
    Ok(())
}

/// Drop the links from `assets`, which are about to be found again. A big pack has tens of thousands, so it's done in slices:
/// others may see some of them gone.
fn forget_links<'a>(conn: &rusqlite::Connection, assets: impl Iterator<Item = &'a str>) -> Result<()> {
    let mut slices = db::Slices::new(conn, "ingest::mod::forget_links");
    for id in assets {
        slices.tx()?.prepare_cached("DELETE FROM asset_links WHERE from_id = ?1")?.execute([id])?;
    }
    slices.commit()
}

/// Analyze a pack's files again and redo their rule tags. `only`: just these assets (files changed where they sit in a
/// watched folder), with the rest of the pack still read for its license and its texture sets.
pub(crate) fn retag_pack(state: &AppState, rt: &Handle, pack_id: &str, only: Option<&HashSet<String>>) -> Result<()> {
    struct Row {
        id: String,
        rel: String,
        hash: String,
        human: bool,
        kind: String,
    }
    let mut conn = state.pool.get()?;
    // A watched pack's files are read from its folder; they're never copied in. Models are drawn turned as the
    // pack's are, but for the ones a conversion rule already turned upright.
    let (watched, facing) =
        (crate::locations::watched_root(&conn, pack_id)?.is_some(), db::pack_facing(&conn, pack_id)?);
    let upright = db::upright_models(&conn, pack_id)?;
    let rows: Vec<Row> = {
        let mut stmt = conn.prepare(&format!(
            "SELECT id, path, blob_hash, human_edited, kind FROM assets a
              WHERE pack_id = ?1 AND NOT {} AND NOT {} AND NOT {} AND NOT {} ORDER BY path",
            crate::materials::IS_MATERIAL,
            crate::takes::IS_TAKE,
            crate::songs::IS_SONG,
            crate::pieces::IS_PIECE
        ))?;
        stmt.query_map([pack_id], |r| {
            Ok(Row { id: r.get(0)?, rel: r.get(1)?, hash: r.get(2)?, human: r.get::<_, i64>(3)? != 0, kind: r.get(4)? })
        })?
        .collect::<rusqlite::Result<_>>()?
    };
    let todo: Vec<&Row> = rows.iter().filter(|r| only.is_none_or(|o| o.contains(&r.id))).collect();
    // Removed however this ends: an error partway left every file fetched for it behind.
    let scratch = state.cfg.scratch(&format!("retag-{pack_id}-"))?;
    let work = scratch.path().to_owned();
    conn.execute(
        "UPDATE packs SET files_total = ?2, files_done = 0 WHERE id = ?1",
        params![pack_id, todo.len() as i64],
    )?;

    crate::extract::read_unreal_settings(state, rt, &conn, pack_id)?;
    let origins = crate::extract::pack_origins(&conn, pack_id)?;
    // The license comes first, from just the license files: every file's tags carry it.
    let license =
        license_of(state, rt, &work, rows.iter().filter(|r| tagger::is_license_file(&r.rel)).map(|r| r.hash.as_str()))?;
    let sets = MapSets::new(
        rows.iter()
            .filter(|r| r.kind == AssetKind::Texture.as_str() || could_be_texture(&r.rel))
            .map(|r| r.rel.as_str()),
    );
    let human: HashSet<&str> = rows.iter().filter(|r| r.human).map(|r| r.id.as_str()).collect();

    let mut refs = HashMap::new();
    let unread = pipeline(
        pack_id,
        &todo,
        |r| &r.rel,
        |r| {
            // Each file is fetched into a folder of its own at its place in the pack; a model brings the files it
            // depends on (its MTL, its textures), so the thumbnail is drawn with them.
            let dir = work.join(&r.id);
            let rel = safe_rel_path(&r.rel).with_context(|| format!("unsafe path in pack: {}", r.rel))?;
            let local = dir.join(&rel);
            if matches!(ext_of(&r.rel).as_str(), "obj" | "fbx" | "gltf" | "dae") {
                fetch_dependencies(state, rt, &r.id, &dir)?;
            }
            if let Some(parent) = local.parent() {
                fs::create_dir_all(parent)?;
            }
            rt.block_on(state.blobs.download_to(&r.hash, &local)).with_context(|| r.rel.clone())?;
            let blob = StoredBlob { hash: r.hash.clone(), size: fs::metadata(&local)?.len() };
            let facing = if upright.contains(&r.id) { hoard_core::Facing::default() } else { facing };
            let mut item = crate::meshes::facing(facing, || analyze_one(local, &dir, r.rel.clone(), Some(blob)))
                .with_context(|| r.rel.clone())?;
            if let Some(o) = origins.get(&r.id) {
                carry_origin(&mut item, o);
            }
            item.asset_id = Some(r.id.clone());
            Ok(item)
        },
        |mut batch, done| {
            for it in &mut batch {
                apply_pack_rules(it, &sets, license);
            }
            let previews = upload_all(state, rt, &mut batch, !watched)?;
            let dirs: Vec<PathBuf> =
                batch.iter().filter_map(|it| it.asset_id.as_ref()).map(|id| work.join(id)).collect();
            let now = db::now();
            let tx = db::transaction(&conn, "ingest::mod::retag_pack")?;
            for (item, Previews { thumb, views, source, preview, lite }) in batch.into_iter().zip(previews) {
                let id = item.asset_id.clone().unwrap_or_default();
                if !still_has(&tx, &id, &item.blob.hash)? {
                    continue;
                }
                if let Some(t) = &thumb {
                    insert_blob(&tx, t, &now)?;
                }
                // (Cached: the assets table's indexes and triggers make compiling these cost more than running them.)
                forget_read_tags(&tx, &id)?;
                tx.prepare_cached(
                    // A thumbnail a browser drew stays: it shows the model as the viewer does. A .blend's thumbnail is
                    // its own preview, or one drawn from its conversion (below); analysis that can't draw one
                    // otherwise keeps the one it has. One drawn now is marked as drawn the way thumbnails are drawn
                    // now, even when it comes out the same, so it isn't drawn again.
                    "UPDATE assets SET meta = ?2, kind = ?3,
                            thumb_hash = CASE WHEN thumb_source IS NOT NULL THEN thumb_hash WHEN ext = 'blend' THEN ?4
                                              ELSE COALESCE(?4, thumb_hash) END,
                            thumb_drawn = CASE WHEN thumb_source IS NULL AND ?4 IS NOT NULL
                                               THEN MAX(thumb_drawn, ?9) ELSE thumb_drawn END,
                            words = ?5, source_description = COALESCE(?10, source_description),
                            category = CASE WHEN ?6 THEN category ELSE ?7 END, updated_at = ?8
                     WHERE id = ?1",
                )?
                .execute(params![
                    id,
                    serde_json::Value::Object(item.analysis.meta).to_string(),
                    item.kind.as_str(),
                    thumb.as_ref().map(|t| t.hash.clone()),
                    tagger::fts_words(&item.rel),
                    human.contains(id.as_str()),
                    item.category,
                    now,
                    crate::thumbs::drawn(item.kind.as_str()),
                    item.analysis.description,
                ])?;
                if item.analysis.no_surfaces {
                    crate::thumbs::keep(&tx, &id)?;
                }
                write_tags(&tx, &id, item.tags)?;
                db::reindex_asset(&tx, &id)?;
                // A converted model's rig comes from its conversion, and stays.
                if item.analysis.rig.is_some() || !convert::CONVERTIBLE.contains(&item.ext.as_str()) {
                    crate::animations::store(&tx, &id, item.analysis.rig.as_ref())?;
                }
                store_derivative(&tx, &id, "views", views.as_ref(), &now)?;
                store_derivative(&tx, &id, "source", source.as_ref(), &now)?;
                store_derivative(&tx, &id, "preview", preview.as_ref(), &now)?;
                store_derivative(&tx, &id, crate::previews::LITE, lite.as_ref(), &now)?;
                if !item.refs.is_empty() {
                    refs.insert(id, item.refs);
                }
            }
            tx.execute("UPDATE packs SET files_done = ?2 WHERE id = ?1", params![pack_id, done as i64])?;
            tx.commit()?;
            for d in dirs {
                fs::remove_dir_all(d).ok();
            }
            Ok(())
        },
    )?;

    let ids = serde_json::to_string(&todo.iter().map(|r| &r.id).collect::<Vec<_>>())?;
    issues::read_again(&conn, pack_id, &ids, &unread)?;
    forget_links(&conn, todo.iter().map(|r| r.id.as_str()))?;
    let tx = db::transaction(&conn, "ingest::mod::retag_pack")?;
    if let Some(l) = license {
        tx.execute("UPDATE packs SET license = ?2 WHERE id = ?1", params![pack_id, l])?;
    }
    tx.execute("UPDATE packs SET files_done = files_total WHERE id = ?1", [pack_id])?;
    tx.commit()?;
    links::link_pack(&conn, pack_id, &refs)?;
    links::assign_families(&conn, pack_id)?;
    drop(scratch);
    convert::thumbs_from_conversions(state, rt, pack_id)?;
    crate::animations::rigs_from_conversions(state, rt, pack_id)?;
    // Materials first: they say which characters are dressed, and so which its animations are drawn on.
    crate::materials::detect_logged(state, rt, &mut conn, pack_id);
    animations_in(state, rt, pack_id);
    read_pack_files(state, rt, pack_id, false, None);
    Ok(())
}

/// With a pack read (again): its files of many takes made into an animation each, and its animations drawn.
fn animations_in(state: &AppState, rt: &Handle, pack_id: &str) {
    rt.block_on(crate::takes::make_logged(state, pack_id));
    rt.block_on(crate::pieces::make_logged(state, pack_id));
    let _in_runtime = rt.enter();
    crate::motion::pack_in(state);
}

/// Name, tag and describe the pack from the store's files in it (a Megascans `<id>.json`). A file that can't be
/// read doesn't fail the pack.
fn read_pack_files(state: &AppState, rt: &Handle, pack_id: &str, auto_name: bool, folder: Option<String>) {
    match rt.block_on(crate::sidecar::apply(state, pack_id, auto_name, folder)) {
        Ok(a) if a.files > 0 => {
            tracing::info!(pack = pack_id, files = a.files, renamed = ?a.renamed, "read the pack's store files");
        }
        Ok(_) => {}
        Err(e) => {
            tracing::warn!(pack = pack_id, error = %format!("{e:#}"), "could not read the pack's store files");
            issues::note_in(state, issues::STORE_FILES, issues::At::pack(pack_id), &format!("{e:#}"));
            return;
        }
    }
    issues::clear_in(state, &[issues::STORE_FILES], issues::At::pack(pack_id));
}

/// Store archives are unpacked within the regular budget, then filtered before analysis.
/// Metadata and model dependencies remain until ingest has consumed them.
pub(crate) fn prepare_store(staging: &Path, max: u64, pack: &str) -> Result<usize> {
    let budget = Budget::new(max, pack);
    expand_archives(staging, &budget, 0)?;
    anyhow::ensure!(
        budget.unpack_failures.lock().unwrap_or_else(std::sync::PoisonError::into_inner).is_empty(),
        "store archive could not be unpacked"
    );
    let mut count = 0;
    for path in listed(staging)? {
        let rel = rel_of(staging, &path);
        if !crate::stores::candidate(&rel) {
            fs::remove_file(path)?;
            continue;
        }
        let ext = ext_of(&rel);
        if ext == "uasset"
            || !matches!(AssetKind::from_ext(&ext), AssetKind::Other | AssetKind::Document | AssetKind::Data)
        {
            count += 1;
        }
    }
    Ok(count)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ext() {
        assert_eq!(ext_of("a/b/Thing.PNG"), "png");
    }

    /// A pack whose files were all read can finish without its upload; one stopped partway, or with nothing in it,
    /// can't.
    #[test]
    fn a_pack_read_before_a_stop_is_told_apart() {
        let conn = db::test_library();
        conn.execute_batch(
            "INSERT INTO packs (id, name, status, created_at, files_total, files_done) VALUES
               ('read', 'Read', 'ingesting', 'x', 2, 2),
               ('partway', 'Partway', 'ingesting', 'x', 2, 1),
               ('empty', 'Empty', 'ingesting', 'x', 0, 0);
             INSERT INTO blobs (hash, size, created_at) VALUES ('h1', 1, 'x'), ('h2', 1, 'x');
             INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, created_at, updated_at) VALUES
               ('a1', 'read', 'h1', 'a.png', 'a', 'png', 'texture', 'x', 'x'),
               ('a2', 'partway', 'h2', 'a.png', 'a', 'png', 'texture', 'x', 'x');",
        )
        .unwrap();
        assert!(read_before_a_stop(&conn, "read").unwrap());
        assert!(!read_before_a_stop(&conn, "partway").unwrap());
        assert!(!read_before_a_stop(&conn, "empty").unwrap());
        assert!(!read_before_a_stop(&conn, "gone").unwrap());
    }
}
