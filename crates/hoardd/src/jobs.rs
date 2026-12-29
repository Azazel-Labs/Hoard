//! Durable background job queue in SQLite. Jobs survive restarts; anything left `running` after a crash
//! is re-queued at startup.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicUsize, Ordering};
use std::sync::{Arc, LazyLock, Mutex, PoisonError};
use std::time::Duration;

use anyhow::{Context, Result};
use futures_util::{FutureExt, StreamExt, stream};
use hoard_core::PackStatus;
use rusqlite::params;
use tracing::Instrument;

use crate::AppState;
use crate::error::{ApiResult, AppError};
use crate::i18n::tr;
use crate::{db, ingest, llm};
use axum::http::StatusCode;

pub(crate) const INGEST: &str = "ingest";
pub(crate) const RETAG: &str = "retag";
pub(crate) const LLM_TAG: &str = "llm_tag";
pub(crate) const CONVERT: &str = "convert";
pub(crate) const UNREAL: &str = "unreal_convert";
/// Convert the files the conversion rules match in a pack (see [`crate::reformat`]).
pub(crate) const REFORMAT: &str = "reformat";
pub(crate) const SCAN: &str = "scan_location";
pub(crate) const RELOCATE: &str = "relocate";
pub(crate) const LOOKS: &str = "looks";
/// "More like this" for sounds: listen to sounds that haven't been (see [`crate::sounds`]).
pub(crate) const SOUNDS: &str = "sounds";
pub(crate) const MATERIALS: &str = "materials";
/// Find a pack's songs that come in several files, listening to what their names leave open (see [`crate::songs`]).
pub(crate) const SONGS: &str = "songs";
/// Image search: embed thumbnails that have no embedding yet (see [`crate::clip`]).
pub(crate) const EMBED: &str = "embed";
/// Sound search: embed sounds that have no embedding yet (see [`crate::clap`]).
pub(crate) const HEAR: &str = "hear";
/// Read the store's files in a pack again (a Megascans JSON): name, tags and description.
pub(crate) const READ_FILES: &str = "read_files";
/// Look up the next pack's store page (see [`crate::store_lookup`]).
pub(crate) const STORE_LOOKUP: &str = "store_lookup";
/// Record the size of some of a pack's models, `{"assets": [ids]}`, without analyzing them again (see
/// [`measure_models`]).
pub(crate) const MEASURE: &str = "measure_models";

/// Work someone is waiting on, run before anything else: a pack being read, a watched folder looked over, the library
/// moved.
pub(crate) const URGENT: &[&str] = &[INGEST, SCAN, RELOCATE];
/// Work nobody is waiting on, run after everything else: the AI's tags, search, "more like this", songs, store pages, models'
/// sizes. It never has every worker at once, and stops partway when asked (see [`stop`]).
pub(crate) const BACKGROUND: &[&str] = &[
    LLM_TAG,
    LOOKS,
    SOUNDS,
    SONGS,
    EMBED,
    HEAR,
    STORE_LOOKUP,
    MEASURE,
    crate::api::placement::JOB,
    crate::see_through::JOB,
];

/// The running background jobs, by id, with what stops each.
static STOPPERS: LazyLock<Mutex<HashMap<i64, Arc<tokio::sync::Notify>>>> = LazyLock::new(Default::default);

fn stoppers<R>(f: impl FnOnce(&mut HashMap<i64, Arc<tokio::sync::Notify>>) -> R) -> R {
    f(&mut STOPPERS.lock().unwrap_or_else(PoisonError::into_inner))
}

/// With the backoff below, the last try comes about 15 minutes after the first: long enough for a local model
/// that's still downloading on the first start of the compose stack.
const MAX_LLM_ATTEMPTS: i64 = 5;

/// Jobs the workers are running now.
static WORKING: AtomicUsize = AtomicUsize::new(0);
/// One of [`WORKING`], counted off when dropped, even by a job that panicked.
struct Working;

impl Working {
    fn start() -> Self {
        WORKING.fetch_add(1, Ordering::Relaxed);
        Self
    }
}

impl Drop for Working {
    fn drop(&mut self) {
        WORKING.fetch_sub(1, Ordering::Relaxed);
    }
}

/// Whether a job was last kept from starting for want of memory, so that's logged when it changes, not each time.
static HELD_BACK: AtomicBool = AtomicBool::new(false);

/// Starts as many workers as Settings can ask for; the ones past the current count stay idle (checking every couple
/// of seconds, and never taking a wake-up meant for a working one) so the count can change without a restart.
pub(crate) fn spawn_workers(state: &AppState) {
    for n in 0..crate::settings::MAX_WORKERS {
        let state = Arc::clone(state);
        tokio::spawn(async move {
            tracing::debug!(worker = n, "job worker started");
            loop {
                if n >= state.settings.get().workers {
                    tokio::time::sleep(Duration::from_secs(2)).await;
                    continue;
                }
                match next_job(&state).await {
                    Ok(Some(job)) => {
                        // Everything the job logs says which it is, its database writes included (see
                        // `db::began_writing`).
                        let span = tracing::info_span!("job", id = job.id, kind = %job.kind, pack = job.pack_id.as_deref().unwrap_or(""));
                        let _working = Working::start();
                        run(&state, job).instrument(span).await;
                    }
                    Ok(None) => {
                        tokio::select! {
                            () = state.wake.notified() => {}
                            () = tokio::time::sleep(Duration::from_secs(5)) => {}
                        }
                    }
                    Err(e) => {
                        tracing::error!(error = ?e, "job queue error");
                        tokio::time::sleep(Duration::from_secs(5)).await;
                    }
                }
            }
        });
    }
}

async fn next_job(state: &AppState) -> Result<Option<db::JobRow>> {
    // Out of disk or memory, or the cache at its limit: what's queued waits, rather than failing one pack after
    // another (see `pause`).
    crate::pause::look_at_disk();
    if crate::pause::is_paused() {
        return Ok(None);
    }
    let now = state.settings.get();
    // One job always runs; another starts only with the memory Settings asks to be free, if it asks.
    if now.workers_free_memory > 0 && WORKING.load(Ordering::Relaxed) > 0 {
        let short = crate::pause::short_of_memory(now.workers_free_memory);
        if short.is_some() != HELD_BACK.swap(short.is_some(), Ordering::Relaxed) {
            if let Some((free, need)) = short {
                tracing::info!(
                    free = %crate::maintenance::human_bytes(free),
                    need = %crate::maintenance::human_bytes(need),
                    "no further job starts until more memory is free"
                );
            } else {
                tracing::info!("memory to spare again: further jobs can start");
            }
        }
        if short.is_some() {
            return Ok(None);
        }
    }
    // With more than one worker, one is kept from background work.
    let slots = now.workers.saturating_sub(1).max(1);
    let unreal = now.unreal_workers;
    let exporting = crate::unreal_editor::exporting();
    db::call(&state.pool, move |c| db::claim_job_limited(c, slots, unreal, exporting)).await
}

/// How a job reads in the activity list.
pub(crate) fn job_label(kind: &str, pack: Option<&str>) -> String {
    let pack = pack.map_or_else(|| tr!("server-job-a-pack"), str::to_owned);
    let pack = pack.as_str();
    match kind {
        INGEST => tr!("server-job-ingest", pack = pack),
        RETAG => tr!("server-job-retag", pack = pack),
        LLM_TAG => tr!("server-job-llm-tag", pack = pack),
        CONVERT => tr!("server-job-convert", pack = pack),
        UNREAL => tr!("server-job-unreal", pack = pack),
        REFORMAT => tr!("server-job-reformat", pack = pack),
        SCAN => tr!("server-job-scan"),
        RELOCATE => tr!("server-job-relocate"),
        LOOKS => tr!("server-job-looks"),
        SOUNDS => tr!("server-job-sounds"),
        EMBED => tr!("server-job-embed"),
        HEAR => tr!("server-job-hear"),
        MATERIALS => tr!("server-job-materials", pack = pack),
        SONGS => tr!("server-job-songs", pack = pack),
        READ_FILES => tr!("server-job-read-files", pack = pack),
        STORE_LOOKUP => tr!("server-job-store-lookup"),
        MEASURE => tr!("server-job-measure", pack = pack),
        crate::api::placement::JOB => tr!("server-job-placement"),
        crate::see_through::JOB => tr!("server-job-see-through", pack = pack),
        other => format!("{other} {pack}"),
    }
}

async fn run(state: &AppState, job: db::JobRow) {
    let started = std::time::Instant::now();
    let pack_id = job.pack_id.clone().unwrap_or_default();
    tracing::info!(id = job.id, kind = %job.kind, pack = %pack_id, attempt = job.attempts, "job started");
    let pack_name = match &job.pack_id {
        Some(pid) => {
            let pid = pid.clone();
            db::call(&state.pool, move |c| Ok(db::get_pack(c, &pid)?.map(|p| p.name))).await.ok().flatten()
        }
        None => None,
    };
    let kind = static_kind(&job.kind);
    let activity = crate::activity::start(kind, job_label(&job.kind, pack_name.as_deref()), job.pack_id.as_deref());
    let stopper = BACKGROUND.contains(&kind).then(|| {
        let n = Arc::new(tokio::sync::Notify::new());
        stoppers(|m| m.insert(job.id, Arc::clone(&n)));
        n
    });
    activity.stop_at(stopper.is_some().then(|| stop_path(job.id)));

    // A job that panics is a job failed, not a worker gone with its job left running.
    let work = async {
        match job.kind.as_str() {
            INGEST => {
                let auto_name = job.payload.get("auto_name").and_then(serde_json::Value::as_bool).unwrap_or(false);
                // An upload going into a pack the library had already: its files are in that upload's staging folder.
                let from = job.payload.get("from").and_then(serde_json::Value::as_str).map(str::to_owned);
                let pid = pack_id.clone();
                let replace = job.payload.get("store_replace").and_then(serde_json::Value::as_bool).unwrap_or(false);
                let job_id = job.id;
                let done = blocking(state, move |s, rt| {
                    if replace {
                        let staging = s.cfg.staging_dir().join(from.as_deref().context("missing replacement staging")?);
                        anyhow::ensure!(staging.is_dir(), "replacement staging is missing");
                        let mut conn = s.pool.get()?;
                        crate::stores::wizard::reset_pack(&mut conn, &pid, job_id)?;
                    }
                    ingest::ingest_pack(s, rt, &pid, auto_name, from.as_deref())
                })
                .await;
                if done.is_ok() {
                    crate::context::fill_store_text(state, &pack_id).await;
                    crate::store_lookup::start(state).await;
                }
                done
            }
            RETAG => {
                let then_llm = job.payload.get("then_llm").and_then(serde_json::Value::as_bool).unwrap_or(false);
                // Just some of the pack's assets: files changed where they sit in a watched folder.
                let only: Option<HashSet<String>> =
                    job.payload.get("assets").and_then(|a| serde_json::from_value(a.clone()).ok());
                blocking(state, move |s, rt| {
                    ingest::retag_pack(s, rt, &pack_id, only.as_ref())?;
                    let conn = s.pool.get()?;
                    if only.is_some() {
                        // A changed model is converted again.
                        crate::convert::maybe_enqueue(s, &conn, &pack_id)?;
                    }
                    ingest::finish_rules_stage(s, &conn, &pack_id, then_llm)
                })
                .await
            }
            LLM_TAG => llm::tag_pack(state, &pack_id).await,
            CONVERT => crate::convert::convert_pack(state, &pack_id).await,
            UNREAL => {
                let req = serde_json::from_value(job.payload.clone()).unwrap_or_default();
                crate::extract::convert_pack(state, &pack_id, req).await.map(|_| ())
            }
            REFORMAT => {
                let req = serde_json::from_value(job.payload.clone()).unwrap_or_default();
                crate::reformat::run_job(state, &pack_id, req).await
            }
            SCAN => match job.payload.get("location").and_then(serde_json::Value::as_i64) {
                Some(loc) => {
                    let full = job.payload.get("full").and_then(serde_json::Value::as_bool).unwrap_or(true);
                    blocking(state, move |s, _| crate::scan::scan(s, loc, full).map(|_| ())).await
                }
                None => Err(anyhow::anyhow!("scan job without a location")),
            },
            RELOCATE => {
                crate::relocate::run(state, serde_json::from_value(job.payload.clone()).unwrap_or_default()).await
            }
            LOOKS => crate::looks::run_job(state).await,
            SOUNDS => crate::sounds::run_job(state).await,
            EMBED => crate::clip::run_job(state).await,
            HEAR => crate::clap::run_job(state).await,
            MATERIALS => blocking(state, move |s, rt| crate::materials::run_job(s, rt, &pack_id)).await,
            SONGS => crate::songs::run_job(state, &pack_id).await,
            READ_FILES => read_files(state, &pack_id).await,
            STORE_LOOKUP => crate::store_lookup::run(state, &activity).await,
            MEASURE => measure_models(state, &pack_id, &job.payload).await,
            crate::see_through::JOB => crate::see_through::run_job(state, &pack_id).await,
            crate::api::placement::JOB => crate::api::placement::run_job(state, job.pack_id.as_deref()).await,
            other => Err(anyhow::anyhow!("unknown job kind {other}")),
        }
    };
    let work = async {
        std::panic::AssertUnwindSafe(work).catch_unwind().await.unwrap_or_else(|_| {
            tracing::error!(id = job.id, kind = %job.kind, "job panicked");
            Err(anyhow::anyhow!("the {} job panicked", job.kind))
        })
    };
    // A background job asked to stop is let go at its next wait: what it has written stays, the rest is left undone.
    let result: Option<Result<()>> = match &stopper {
        Some(n) => tokio::select! {
            r = work => Some(r),
            () = n.notified() => None,
        },
        None => Some(work.await),
    };
    stoppers(|m| m.remove(&job.id));
    let Some(result) = result else {
        forget_stopped(state, &job).await;
        return;
    };

    let (error, retry, pack_update) = outcome(&job, &result);
    let id = job.id;
    let pack_id = job.pack_id.clone();
    let kind = job.kind.clone();
    // One named write for the job and its pack, rather than one each: each waited its own turn for the write lock.
    let res = db::call(&state.pool, move |c| {
        let c = db::transaction(c, "jobs::finish")?;
        db::finish_job(&c, id, error.as_deref(), retry)?;
        match (pack_id, pack_update) {
            (Some(pid), Some((status, msg))) => db::set_pack_status(&c, &pid, status, Some(&msg))?,
            // Nothing left to finish its pack (this was the last step, and it failed, or forgot to): it's ready.
            (Some(pid), None) if retry.is_none() => {
                let note = error.as_deref().map(|e| format!("{kind} stopped: {e}"));
                if db::settle_packs(&c, Some(&pid), note.as_deref())? > 0 {
                    tracing::warn!(pack = %pid, kind = %kind, "a job left its pack unfinished; it's ready as it is");
                }
            }
            _ => {}
        }
        c.commit()?;
        Ok(())
    })
    .await;
    if let Err(e) = res {
        tracing::error!(error = ?e, "could not record job result");
    }
    tracing::info!(id = job.id, kind = %job.kind, ok = result.is_ok(), secs = started.elapsed().as_secs_f32(), "job finished");
    // New or changed thumbnails get their colors and look worked out.
    if result.is_ok() && matches!(job.kind.as_str(), INGEST | RETAG | CONVERT | UNREAL | REFORMAT | SCAN | MATERIALS) {
        crate::looks::schedule(state).await;
    }
}

/// What a job's end is recorded as: its error, how long until it's tried again (if it is), and what its pack becomes.
fn outcome(job: &db::JobRow, result: &Result<()>) -> (Option<String>, Option<i64>, Option<(PackStatus, String)>) {
    let short = result.as_ref().err().and_then(crate::pause::ran_out);
    match (result, short) {
        (Ok(()), _) => (None, None, None),
        // The disk or memory ran out: that's the machine, not the pack. The job goes back in the queue, and the queue
        // stops until someone makes room and resumes it. It picks up where it was: an ingest keeps its staging folder
        // until it's done and skips the files it has already read (`db::known_paths`).
        (Err(e), Some(short)) => {
            let msg = format!("{e:#}");
            crate::pause::pause(short, msg.clone());
            tracing::warn!(issue_scope = "library", id = job.id, kind = %job.kind, error = %msg, "job waits for room");
            (Some(msg), Some(0), None)
        }
        (Err(e), None) => {
            let msg = format!("{e:#}");
            tracing::error!(issue_scope = "library", id = job.id, kind = %job.kind, error = %msg, "job failed");
            match job.kind.as_str() {
                // LLM endpoints flake (rate limits, cold or still-downloading local models): back off (30 s, 2 min,
                // 4.5 min, 8 min) and retry, and if it keeps failing, the pack is still usable with rule tags, so
                // mark it ready with a note.
                LLM_TAG if job.attempts < MAX_LLM_ATTEMPTS => (Some(msg), Some(30 * job.attempts * job.attempts), None),
                LLM_TAG => (Some(msg.clone()), None, Some((PackStatus::Ready, format!("LLM tagging gave up: {msg}")))),
                // Ingest moves files out of staging as it goes, so it isn't safely re-runnable.
                INGEST | RETAG => (Some(msg.clone()), None, Some((PackStatus::Failed, msg))),
                // A hosted service that said no (a wrong key, an outage past its retries) is asked again in an hour.
                EMBED if crate::clip::is_hosted() => (Some(msg), Some(3600), None),
                _ => (Some(msg), None, None),
            }
        }
    }
}

/// A job's kind as one of the constants, for the activity list.
fn static_kind(kind: &str) -> &'static str {
    [
        INGEST,
        RETAG,
        LLM_TAG,
        CONVERT,
        UNREAL,
        REFORMAT,
        SCAN,
        RELOCATE,
        LOOKS,
        SOUNDS,
        EMBED,
        HEAR,
        MATERIALS,
        SONGS,
        READ_FILES,
        STORE_LOOKUP,
        MEASURE,
        crate::api::placement::JOB,
        crate::see_through::JOB,
    ]
    .into_iter()
    .find(|k| *k == kind)
    .unwrap_or("job")
}

/// A job stopped partway is gone from the queue, and its pack is ready with what it got.
async fn forget_stopped(state: &AppState, job: &db::JobRow) {
    tracing::info!(id = job.id, kind = %job.kind, pack = ?job.pack_id, "job stopped");
    let (id, pack) = (job.id, job.pack_id.clone());
    let res = db::call(&state.pool, move |c| {
        c.execute("DELETE FROM jobs WHERE id = ?1", [id])?;
        if let Some(p) = pack {
            db::settle_packs(c, Some(&p), None)?;
        }
        Ok(())
    })
    .await;
    if let Err(e) = res {
        tracing::error!(error = ?e, "could not record a stopped job");
    }
}

/// Stopping background work: one job, every job of a kind, or a Maintenance task. An admin's to do.
pub(crate) fn operations() -> Vec<crate::catalog::Operation> {
    use crate::catalog::Access::Admin;
    vec![
        Admin.post("/api/admin/jobs/stop", stop_kind_route).named(
            "stop_jobs_of_kind",
            "Stop every job of a kind (`{\"kind\": \"llm_tag\"}`, a kind `list_jobs` shows), waiting or running; \
             answers with how many.",
        ),
        Admin.post("/api/admin/jobs/{id}/stop", stop_route).named(
            "stop_job",
            "Stop one job: one waiting is taken off the queue (204), one running is asked to stop at its next wait (202).",
        ),
        Admin.post("/api/admin/jobs/resume", resume_route).named(
            "resume_jobs",
            "Hand out background work again after it paused because the disk or memory ran out (`paused` in the              stats). Refused (409) while free space is still too low.",
        ),
        Admin.post("/api/admin/maintenance/{task}/stop", crate::maintenance::stop_route).named(
            "stop_maintenance",
            "Ask a running Maintenance task to stop after what it's doing now.",
        ),
    ]
}

pub(crate) fn stop_path(id: i64) -> String {
    format!("/api/admin/jobs/{id}/stop")
}

/// Stop a job: one waiting is taken off the queue, and a background one running is let go at its next wait. Reading a
/// pack isn't stopped, waiting or not, since its files wait in staging: deleting the pack is what does that.
pub(crate) async fn stop(state: &AppState, id: i64) -> ApiResult<StatusCode> {
    if let Some(n) = stoppers(|m| m.get(&id).cloned()) {
        n.notify_one();
        return Ok(StatusCode::ACCEPTED);
    }
    let found: Option<(String, String)> = db::call(&state.pool, move |c| {
        use rusqlite::OptionalExtension as _;
        let found: Option<(String, String, Option<String>)> = c
            .query_row("SELECT kind, status, pack_id FROM jobs WHERE id = ?1", [id], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?))
            })
            .optional()?;
        let Some((kind, status, pack)) = found else { return Ok(None) };
        if status == "queued" && kind != INGEST {
            c.execute("DELETE FROM jobs WHERE id = ?1 AND status = 'queued'", [id])?;
            if let Some(p) = pack {
                db::settle_packs(c, Some(&p), None)?;
            }
            return Ok(Some((kind, "stopped".to_owned())));
        }
        Ok(Some((kind, status)))
    })
    .await?;
    match found {
        Some((_, status)) if status == "stopped" => Ok(StatusCode::NO_CONTENT),
        Some((kind, status)) if status == "queued" || status == "running" => {
            Err(AppError::conflict(tr!("error-job-cant-stop", job = job_label(&kind, None))))
        }
        _ => Err(AppError::not_found(tr!("error-job-not-found"))),
    }
}

/// Stop every job of one kind, waiting or running (as [`stop`] would each): for after a big import, to call off the
/// AI tagging it queued. How many were stopped.
pub(crate) async fn stop_kind(state: &AppState, kind: String) -> Result<usize> {
    if kind == INGEST {
        return Ok(0);
    }
    let (queued, running): (usize, Vec<i64>) = db::call(&state.pool, move |c| {
        let packs: Vec<Option<String>> = c
            .prepare("DELETE FROM jobs WHERE kind = ?1 AND status = 'queued' RETURNING pack_id")?
            .query_map([&kind], |r| r.get(0))?
            .collect::<rusqlite::Result<_>>()?;
        for p in packs.iter().flatten() {
            db::settle_packs(c, Some(p), None)?;
        }
        let running = c
            .prepare("SELECT id FROM jobs WHERE kind = ?1 AND status = 'running'")?
            .query_map([&kind], |r| r.get(0))?
            .collect::<rusqlite::Result<Vec<i64>>>()?;
        Ok((packs.len(), running))
    })
    .await?;
    let stopped = running.into_iter().filter_map(|id| stoppers(|m| m.get(&id).cloned())).inspect(|n| n.notify_one());
    Ok(queued + stopped.count())
}

/// `POST /api/admin/jobs/{id}/stop`: 204 when a waiting job is gone, 202 when a running one has been asked to stop.
pub(crate) async fn stop_route(
    axum::extract::State(state): axum::extract::State<AppState>,
    axum::extract::Path(id): axum::extract::Path<i64>,
) -> ApiResult<StatusCode> {
    stop(&state, id).await
}

#[derive(serde::Deserialize, schemars::JsonSchema)]
pub(crate) struct StopKind {
    kind: String,
}

/// `POST /api/admin/jobs/stop` with `{"kind": "llm_tag"}`: stop every job of that kind, `{"stopped": n}`.
pub(crate) async fn stop_kind_route(
    axum::extract::State(state): axum::extract::State<AppState>,
    axum::Json(body): axum::Json<StopKind>,
) -> ApiResult<axum::Json<serde_json::Value>> {
    let stopped = stop_kind(&state, body.kind).await?;
    state.wake.notify_waiters();
    Ok(axum::Json(serde_json::json!({ "stopped": stopped })))
}

/// `POST /api/admin/jobs/resume`: background work starts again, unless the disk is still nearly full or the cache is
/// still at its limit.
pub(crate) async fn resume_route(axum::extract::State(state): axum::extract::State<AppState>) -> ApiResult<StatusCode> {
    if let Some((free, _)) = crate::room::least_free()
        && free < crate::pause::LOW_DISK
    {
        return Err(AppError::conflict(tr!(
            "error-resume-low-disk",
            free = crate::maintenance::human_bytes(free),
            need = crate::maintenance::human_bytes(crate::pause::LOW_DISK)
        )));
    }
    if let Some(cache) = crate::room::usage()
        && cache.used >= cache.limit
    {
        return Err(AppError::conflict(tr!(
            "error-resume-cache-full",
            used = crate::maintenance::human_bytes(cache.used),
            limit = crate::maintenance::human_bytes(cache.limit)
        )));
    }
    crate::pause::resume();
    state.wake.notify_waiters();
    Ok(StatusCode::NO_CONTENT)
}

/// Read the store's files in a pack again. What they say may find its store page now, so a pack without one is
/// looked up again.
async fn read_files(state: &AppState, pack_id: &str) -> Result<()> {
    crate::sidecar::apply(state, pack_id, false, None).await?;
    let pid = pack_id.to_owned();
    db::call(&state.pool, move |c| {
        c.execute(
            "UPDATE pack_context SET store_lookup_at = NULL WHERE pack_id = ?1 AND COALESCE(store_url, '') = ''",
            [pid],
        )?;
        Ok(())
    })
    .await?;
    crate::store_lookup::start(state).await;
    Ok(())
}

/// At startup: read the store's files of packs that have one but were added before Hoard read them.
pub(crate) async fn read_unread_files(state: &AppState) -> Result<()> {
    let n = db::call(&state.pool, |c| {
        let ids: Vec<String> = {
            let (filter, patterns) = crate::sidecar::path_filter();
            let mut stmt = c.prepare(&format!(
                "SELECT p.id FROM packs p
                 WHERE p.description IS NULL AND p.files_read_at IS NULL AND p.status = 'ready'
                   AND EXISTS (SELECT 1 FROM assets a JOIN blobs b ON b.hash = a.blob_hash
                               WHERE a.pack_id = p.id AND b.size <= ? AND {filter})"
            ))?;
            let mut args: Vec<rusqlite::types::Value> = vec![crate::sidecar::SIDECAR_BYTES.into()];
            args.extend(patterns.into_iter().map(Into::into));
            stmt.query_map(rusqlite::params_from_iter(args), |r| r.get(0))?.collect::<rusqlite::Result<_>>()?
        };
        let tx = db::transaction(c, "jobs::read_unread_files")?;
        let mut n = 0;
        for id in &ids {
            if db::enqueue_unless_pending(&tx, READ_FILES, Some(id), &serde_json::json!({}))? {
                n += 1;
            }
        }
        tx.commit()?;
        Ok(n)
    })
    .await?;
    if n > 0 {
        tracing::info!(packs = n, "reading the store files of packs added before Hoard read them");
        state.wake.notify_one();
    }
    Ok(())
}

/// Record each listed model's size, `dimensions` in its meta (see [`crate::meshes::facts`]), where it has none. Only
/// the model's file and the buffers or files it links in are fetched, never its textures, and nothing else in its meta
/// changes: analyzing it again would draw its thumbnail again too, far too much for a whole library. A model that
/// can't be fetched or read is left without, and its pack stays as it is.
async fn measure_models(state: &AppState, pack_id: &str, payload: &serde_json::Value) -> Result<()> {
    let ids: Vec<String> =
        payload.get("assets").and_then(|a| serde_json::from_value(a.clone()).ok()).unwrap_or_default();
    let (total, mut measured) = (ids.len(), 0usize);
    for (done, id) in ids.into_iter().enumerate() {
        crate::activity::job_progress(MEASURE, Some(pack_id), done, total, "models");
        let size = match measure_model(state, &id).await {
            Ok(size) => size,
            Err(e) => {
                tracing::debug!(asset = %id, error = %format!("{e:#}"), "model not measured");
                None
            }
        };
        let Some(size) = size else { continue };
        db::call(&state.pool, move |c| {
            c.prepare_cached("UPDATE assets SET meta = json_set(meta, '$.dimensions', json(?2)) WHERE id = ?1")?
                .execute(params![id, size.to_string()])?;
            Ok(())
        })
        .await?;
        measured += 1;
    }
    tracing::info!(pack = pack_id, measured, of = total, "measured the pack's models");
    Ok(())
}

/// One model's `dimensions`, read from a copy of its file in a scratch folder laid out like its pack; `None` when it
/// has them already, is gone, or isn't in a format Hoard reads.
async fn measure_model(state: &AppState, id: &str) -> Result<Option<serde_json::Value>> {
    use rusqlite::OptionalExtension as _;
    let id = id.to_owned();
    let found = db::call(&state.pool, move |c| {
        let model: Option<(String, String, String)> = c
            .query_row(
                "SELECT path, ext, blob_hash FROM assets WHERE id = ?1 AND json_type(meta, '$.dimensions') IS NULL",
                [&id],
                |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?)),
            )
            .optional()?;
        let Some((path, ext, hash)) = model.filter(|(_, ext, _)| crate::meshes::reads(ext)) else { return Ok(None) };
        // A glTF's buffers and the files a model links in hold its geometry; its textures and materials don't.
        let linked: Vec<(String, String)> = c
            .prepare_cached(
                "SELECT a.path, a.blob_hash FROM asset_links l JOIN assets a ON a.id = l.to_id
                  WHERE l.from_id = ?1 AND l.rel IN ('buffer', 'library')",
            )?
            .query_map([&id], |r| Ok((r.get(0)?, r.get(1)?)))?
            .collect::<rusqlite::Result<_>>()?;
        Ok(Some((path, ext, hash, linked)))
    })
    .await?;
    let Some((path, ext, hash, linked)) = found else { return Ok(None) };
    std::fs::create_dir_all(state.cfg.tmp_dir())?;
    let work = tempfile::Builder::new().prefix("measure-").tempdir_in(state.cfg.tmp_dir())?;
    let place = |rel: &str| ingest::safe_rel_path(rel).map(|p| work.path().join(p));
    let model = place(&path).ok_or_else(|| anyhow::anyhow!("unsafe path in pack: {path}"))?;
    let files: Vec<(PathBuf, String)> = std::iter::once((model.clone(), hash))
        .chain(linked.into_iter().filter_map(|(rel, hash)| Some((place(&rel)?, hash))))
        .collect();
    for (dest, hash) in files {
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent)?;
        }
        state.blobs.download_to(&hash, &dest).await?;
    }
    let facts = crate::heavy::run("measure", move || crate::meshes::facts(&model, &ext, work.path())).await??;
    Ok(facts.get("dimensions").cloned())
}

/// Run CPU/disk-heavy work on a low-priority thread, with a runtime handle for storage calls.
async fn blocking<F>(state: &AppState, f: F) -> Result<()>
where
    F: FnOnce(&AppState, &tokio::runtime::Handle) -> Result<()> + Send + 'static,
{
    let state = Arc::clone(state);
    let rt = tokio::runtime::Handle::current();
    crate::heavy::run("job", move || f(&state, &rt)).await?
}

/// What a scrub found.
pub(crate) struct Scrubbed {
    /// Files checked, of how many there are (fewer when it was stopped).
    pub(crate) total: usize,
    pub(crate) of: usize,
    pub(crate) corrupt: usize,
    pub(crate) missing: usize,
    pub(crate) unreachable: usize,
}

/// Re-hash every blob in storage and record the result. Detects bit rot and missing files on the NAS.
/// `progress` is told (checked, total) as it goes.
pub(crate) async fn scrub(
    state: &AppState,
    progress: &(dyn Fn(usize, usize) + Sync),
    stopped: &(dyn Fn() -> bool + Sync),
) -> Result<Scrubbed> {
    let hashes: Vec<String> = db::call(&state.pool, |c| {
        let mut stmt = c.prepare("SELECT hash FROM blobs ORDER BY verified_at IS NOT NULL, verified_at")?;
        let rows = stmt.query_map([], |r| r.get(0))?.collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    })
    .await?;
    let total = hashes.len();
    let checked = AtomicUsize::new(0);
    let checked = &checked;
    let results: Vec<(String, &'static str)> = stream::iter(hashes)
        .map(|h| async move {
            // Asked to stop: what's left isn't checked, or marked.
            if stopped() {
                return (h, "skipped");
            }
            let n = checked.fetch_add(1, Ordering::Relaxed) + 1;
            progress(n, total);
            let status = match state.blobs.verify(&h).await {
                Ok(Some(true)) => "ok",
                Ok(Some(false)) => "corrupt",
                Ok(None) => "missing",
                Err(e) => {
                    tracing::warn!(hash = %h, error = %e, "could not verify blob");
                    "unreachable"
                }
            };
            (h, status)
        })
        .buffer_unordered(4)
        .collect()
        .await;
    let count = |status: &str| results.iter().filter(|(_, s)| *s == status).count();
    let found = Scrubbed {
        total: total - count("skipped"),
        of: total,
        corrupt: count("corrupt"),
        missing: count("missing"),
        unreachable: count("unreachable"),
    };
    db::call(&state.pool, move |c| {
        let now = db::now();
        let tx = db::transaction(c, "jobs::scrub")?;
        for (h, s) in &results {
            if *s == "unreachable" || *s == "skipped" {
                continue;
            }
            tx.prepare_cached("UPDATE blobs SET status = ?2, verified_at = ?3 WHERE hash = ?1")?
                .execute(params![h, s, now])?;
        }
        tx.commit()?;
        Ok(())
    })
    .await?;
    tracing::info!(
        total,
        corrupt = found.corrupt,
        missing = found.missing,
        unreachable = found.unreachable,
        "scrub complete"
    );
    Ok(found)
}

/// Delete blobs no asset or thumbnail points at. Returns (count, bytes).
pub(crate) async fn gc(state: &AppState) -> Result<(u64, u64)> {
    let orphans: Vec<(String, i64)> = db::call(&state.pool, |c| {
        let mut stmt = c.prepare(
            "SELECT hash, size FROM blobs b
             WHERE NOT EXISTS (SELECT 1 FROM assets a WHERE a.blob_hash = b.hash)
               AND NOT EXISTS (SELECT 1 FROM assets a WHERE a.thumb_hash = b.hash)
               AND NOT EXISTS (SELECT 1 FROM derivatives d WHERE d.blob_hash = b.hash)
               AND NOT EXISTS (SELECT 1 FROM asset_origin o WHERE o.blob_hash = b.hash)",
        )?;
        let rows = stmt.query_map([], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<Vec<_>>>()?;
        Ok(rows)
    })
    .await?;
    delete_unused(state, orphans).await
}

/// Every file a pack's assets use or were made from: all that a change to the pack can leave unused. A converted
/// file's original stays among them after it's let go (`asset_origin.orig_hash` is kept for good), so this read
/// after a conversion still finds the originals it discarded.
pub(crate) fn pack_blobs(c: &rusqlite::Connection, pack: &str) -> Result<Vec<String>> {
    let mut stmt = c.prepare_cached(
        "SELECT blob_hash FROM assets WHERE pack_id = ?1
         UNION SELECT thumb_hash FROM assets WHERE pack_id = ?1 AND thumb_hash IS NOT NULL
         UNION SELECT o.blob_hash FROM asset_origin o JOIN assets a ON a.id = o.asset_id
               WHERE a.pack_id = ?1 AND o.blob_hash IS NOT NULL
         UNION SELECT o.orig_hash FROM asset_origin o JOIN assets a ON a.id = o.asset_id
               WHERE a.pack_id = ?1 AND o.orig_hash IS NOT NULL
         UNION SELECT d.blob_hash FROM derivatives d JOIN assets a ON a.id = d.asset_id WHERE a.pack_id = ?1",
    )?;
    let rows = stmt.query_map([pack], |r| r.get(0))?.collect::<rusqlite::Result<Vec<String>>>()?;
    Ok(rows)
}

/// Like [`gc`], but only among `hashes` (see [`pack_blobs`]): after a pack's conversion, a look through every file
/// in the library took a minute or more each time, to find the few dozen the pack let go of.
pub(crate) async fn gc_of(state: &AppState, hashes: Vec<String>) -> Result<(u64, u64)> {
    /// Files looked at per read.
    const STEP: usize = 500;
    let mut unused = Vec::new();
    for step in hashes.chunks(STEP) {
        let step = step.to_vec();
        unused.extend(db::call(&state.pool, move |c| unused_among(c, &step)).await?);
    }
    delete_unused(state, unused).await
}

/// Those of `hashes` that are stored and nothing points at, with their sizes.
fn unused_among(c: &rusqlite::Connection, hashes: &[String]) -> Result<Vec<(String, i64)>> {
    let mut stmt = c.prepare_cached(
        "SELECT hash, size FROM blobs b WHERE hash IN (SELECT value FROM json_each(?1))
           AND NOT EXISTS (SELECT 1 FROM assets a WHERE a.blob_hash = b.hash)
           AND NOT EXISTS (SELECT 1 FROM assets a WHERE a.thumb_hash = b.hash)
           AND NOT EXISTS (SELECT 1 FROM derivatives d WHERE d.blob_hash = b.hash)
           AND NOT EXISTS (SELECT 1 FROM asset_origin o WHERE o.blob_hash = b.hash)",
    )?;
    let list = serde_json::to_string(hashes)?;
    let rows = stmt.query_map([&list], |r| Ok((r.get(0)?, r.get(1)?)))?.collect::<rusqlite::Result<_>>()?;
    Ok(rows)
}

/// Delete these blobs (hash, size) where nothing points at them any more. Returns (count, bytes).
pub(crate) async fn delete_unused(state: &AppState, blobs: Vec<(String, i64)>) -> Result<(u64, u64)> {
    let (mut count, mut bytes) = (0u64, 0u64);
    for (hash, size) in blobs {
        let h = hash.clone();
        // Drop the row first, re-checking references under the write, and only then the bytes.
        let deleted = db::call(&state.pool, move |c| {
            Ok(c.prepare_cached(
                "DELETE FROM blobs WHERE hash = ?1
                   AND NOT EXISTS (SELECT 1 FROM assets a WHERE a.blob_hash = ?1 OR a.thumb_hash = ?1)
                   AND NOT EXISTS (SELECT 1 FROM derivatives d WHERE d.blob_hash = ?1)
                   AND NOT EXISTS (SELECT 1 FROM asset_origin o WHERE o.blob_hash = ?1)",
            )?
            .execute([&h])?)
        })
        .await?;
        if deleted > 0 {
            state.blobs.delete(&hash).await?;
            count += 1;
            bytes += u64::try_from(size).unwrap_or(0);
        }
    }
    Ok((count, bytes))
}

#[cfg(test)]
mod gc_tests {
    use super::{pack_blobs, unused_among};

    /// After a pack's conversion, the files it let go of are found among the pack's own, and a file another pack
    /// still uses, or one the pack never had, isn't touched.
    #[test]
    fn a_packs_discarded_originals_are_found_among_its_own_files() {
        let c = crate::db::test_library();
        c.execute_batch(
            "INSERT INTO packs (id, name, status, created_at) VALUES ('p', 'P', 'ready', 'x'), ('q', 'Q', 'ready', 'x');
             INSERT INTO blobs (hash, size, created_at) VALUES
               ('fbx', 10, 'x'), ('orig', 20, 'x'), ('kept', 30, 'x'), ('shared', 40, 'x'), ('elsewhere', 50, 'x');
             INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, created_at, updated_at) VALUES
               ('a', 'p', 'fbx', 'SM_Chair.fbx', 'SM_Chair', 'fbx', 'model', 'x', 'x'),
               ('b', 'p', 'kept', 'T_Wood.png', 'T_Wood', 'png', 'texture', 'x', 'x'),
               ('c', 'q', 'shared', 'T_Shared.png', 'T_Shared', 'png', 'texture', 'x', 'x');
             -- 'a' was converted from 'orig', which was let go of; 'b' from 'shared', still used by 'c'.
             INSERT INTO asset_origin (asset_id, path, ext, method, converted_at, orig_hash) VALUES
               ('a', 'SM_Chair.uasset', 'uasset', 'native', 'x', 'orig'),
               ('b', 'T_Wood.uasset', 'uasset', 'native', 'x', 'shared');",
        )
        .unwrap();
        let mut theirs = pack_blobs(&c, "p").unwrap();
        theirs.sort();
        assert_eq!(theirs, ["fbx", "kept", "orig", "shared"]);
        assert_eq!(unused_among(&c, &theirs).unwrap(), [("orig".to_owned(), 20)]);
    }
}
