//! Manual Fab imports. Epic sign-in stays in the user's browser; only its one-use code reaches Hoard.
//! The account is a library-wide administrator setting. Tokens never appear in API responses or job payloads.
mod client;
mod download;
pub(crate) use download::safe_path;

use std::collections::BTreeMap;
use std::sync::{LazyLock, Mutex, PoisonError};
use std::time::Duration;

use anyhow::{Context, Result, bail};
use axum::{Extension, Json, extract::State};
use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use tokio_util::sync::CancellationToken;

use crate::{
    AppState,
    auth::Who,
    db,
    error::{ApiResult, AppError},
    i18n::tr,
};

use crate::stores::wizard;

const KEY: &str = "fab_account";
static CONTROL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
static SESSION: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
static CANCEL: LazyLock<Mutex<CancellationToken>> = LazyLock::new(|| Mutex::new(CancellationToken::new()));

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Account {
    generation: String,
    session: Option<client::Session>,
    enabled: bool,
    last_sync: Option<String>,
    running: bool,
    current: Option<String>,
    done: usize,
    total: usize,
    imported: usize,
    skipped: usize,
    failed: usize,
    problem: Option<String>,
    items: BTreeMap<String, Imported>,
    selection: wizard::Selection,
    results: Vec<wizard::Outcome>,
}

#[derive(Clone, Serialize, Deserialize)]
struct Imported {
    build: String,
    pack: Option<String>,
    skipped_files: usize,
}

fn now() -> i64 {
    time::OffsetDateTime::now_utc().unix_timestamp()
}

fn load(c: &Connection) -> Result<Account> {
    let text: Option<String> =
        c.query_row("SELECT value FROM settings WHERE key = ?1", [KEY], |r| r.get(0)).optional()?;
    let Some(text) = text else { return Ok(Account::default()) };
    let mut value: Value = serde_json::from_str(&text)?;
    if let Some(session) = value.get_mut("session") {
        crate::secrets::open(session, &["access_token", "refresh_token"]);
        if session.is_object()
            && (session.get("access_token").and_then(Value::as_str).is_none()
                || session.get("refresh_token").and_then(Value::as_str).is_none())
        {
            value["session"] = Value::Null;
            value["enabled"] = Value::Bool(false);
        }
    }
    Ok(serde_json::from_value(value)?)
}

fn save(c: &Connection, account: &Account) -> Result<()> {
    let mut value = serde_json::to_value(account)?;
    if let Some(session) = value.get_mut("session") {
        crate::secrets::seal(session, &["access_token", "refresh_token"])?;
    }
    c.execute(
        "INSERT INTO settings (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value = excluded.value",
        [KEY, &value.to_string()],
    )?;
    Ok(())
}

async fn read(state: &AppState) -> Result<Account> {
    db::call(&state.pool, |c| load(c)).await
}

async fn change<F>(state: &AppState, generation: String, f: F) -> Result<()>
where
    F: FnOnce(&mut Account) + Send + 'static,
{
    db::call(&state.pool, move |c| {
        let tx = db::transaction(c, "fab::mod::change")?;
        let mut a = load(&tx)?;
        if a.generation == generation {
            f(&mut a);
            save(&tx, &a)?;
        }
        tx.commit()?;
        Ok(())
    })
    .await
}

fn cancel() {
    wizard::cancel("fab");
    let mut token = CANCEL.lock().unwrap_or_else(PoisonError::into_inner);
    token.cancel();
    *token = CancellationToken::new();
}

pub(crate) fn operations() -> Vec<crate::catalog::Operation> {
    use crate::catalog::Access::Admin;
    vec![
        Admin
            .get("/api/admin/stores/fab", status)
            .named("get_fab_sync", "Fab connection and selected import progress; no credentials."),
        Admin
            .post("/api/admin/stores/fab/connect", connect)
            .named(
                "connect_fab",
                "Connect Fab using the one-use code from Epic, then choose portable assets to import.",
            )
            .limit(8192)
            .for_people("Epic authorization codes must be entered by the person in Hoard"),
        Admin
            .post("/api/admin/stores/fab/library", library)
            .named("fab_library", "List owned items with prior import hints; does not download assets."),
        Admin
            .post("/api/admin/stores/fab/import", sync_now)
            .named("import_fab", "Import only selected Fab items; replacement requires explicit reimport selection.")
            .limit(4 << 20),
        Admin
            .post("/api/admin/stores/fab/pause", pause)
            .named("pause_fab", "Cancel remaining Fab downloads; imported packs and history stay."),
        Admin
            .delete("/api/admin/stores/fab", disconnect)
            .named("disconnect_fab", "Forget the Fab session and stop downloading; imported packs and history stay.")
            .for_people("disconnecting an account is for the person using it"),
    ]
}

async fn status(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    let a = read(&state).await?;
    let waiting_editor: i64 = db::call(&state.pool, |c| {
        Ok(c.query_row(
            "SELECT COUNT(*) FROM unreal_status u JOIN assets a ON a.id = u.asset_id
            JOIN settings s ON s.key = 'fab_pack:' || a.pack_id WHERE u.status = 'needs_editor'",
            [],
            |r| r.get(0),
        )?)
    })
    .await?;
    Ok(Json(json!({
        "connected": a.session.is_some(), "name": a.session.as_ref().map(|s| &s.display_name),
        "results":a.results, "progress": wizard::view("fab"), "login_url": client::LOGIN, "enabled": a.enabled, "running": a.running,
        "last_sync": a.last_sync, "current": a.current, "done": a.done, "total": a.total,
        "imported": a.imported, "skipped": a.skipped, "failed": a.failed, "problem": a.problem, "waiting_editor": waiting_editor,
    })))
}

#[derive(Deserialize, schemars::JsonSchema)]
struct Login {
    code: String,
}

async fn connect(
    State(state): State<AppState>,
    Extension(who): Extension<Who>,
    Json(input): Json<Login>,
) -> ApiResult<Json<Value>> {
    who.person()?;
    let code = client::authorization_code(&input.code).map_err(|_| AppError::bad_request(tr!("fab-code-invalid")))?;
    let session = client::exchange("authorization_code", &code)
        .await
        .map_err(|_| AppError::bad_request(tr!("fab-signin-failed")))?;
    let _control = CONTROL.lock().await;
    cancel();
    db::call(&state.pool, move |c| {
        let tx = db::transaction(c, "fab::mod::connect")?;
        let old = load(&tx)?;
        let items = old.items;
        save(
            &tx,
            &Account {
                generation: uuid::Uuid::new_v4().to_string(),
                session: Some(session),
                enabled: false,
                items,
                ..Account::default()
            },
        )?;
        tx.commit()?;
        Ok(())
    })
    .await?;
    if crate::tools::is_auto(&state.settings.get().unreal) {
        crate::unreal_editor::start(&state);
    }
    status(State(state)).await
}

async fn library(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    let _control = CONTROL.lock().await;
    let mut a = read(&state).await?;
    if a.enabled || a.running {
        return Err(AppError::bad_request(tr!("fab-sync-failed")));
    }
    refresh(&state, &mut a).await.map_err(|_| AppError::bad_request(tr!("fab-signin-failed")))?;
    let _activity = crate::activity::start("store_catalog", format!("Fab · {}", tr!("store-phase-catalog")), None);
    let items = client::library(a.session.as_ref().context("Fab is disconnected")?, &CancellationToken::new())
        .await
        .map_err(|_| AppError::bad_request(tr!("fab-signin-failed")))?;
    let entries = db::call(&state.pool, move |c| {
        wizard::entries(
            c,
            "fab",
            items.into_iter().map(|i| {
                let key = format!("{}:{}", i.asset_namespace, i.asset_id);
                let receipt = a.items.get(&key).map(|p| wizard::Receipt { pack: p.pack.clone() });
                (key, i.title, receipt)
            }),
        )
    })
    .await?;
    Ok(Json(json!(entries)))
}
async fn sync_now(State(state): State<AppState>, Json(selection): Json<wizard::Selection>) -> ApiResult<Json<Value>> {
    selection.validate().map_err(|e| AppError::bad_request(e.to_string()))?;
    let _control = CONTROL.lock().await;
    let (generation, total) = db::call(&state.pool, move |c| {
        let tx = db::transaction(c, "fab::select")?;
        let mut a = load(&tx)?;
        anyhow::ensure!(a.session.is_some() && !a.enabled && !a.running, "Fab is disconnected or busy");
        a.generation = uuid::Uuid::new_v4().to_string();
        a.enabled = true;
        a.selection = selection;
        a.problem = None;
        a.current = None;
        a.done = 0;
        a.total = a.selection.items.len();
        a.imported = 0;
        a.skipped = 0;
        a.failed = 0;
        a.results.clear();
        save(&tx, &a)?;
        tx.commit()?;
        Ok((a.generation, a.total))
    })
    .await?;
    cancel();
    wizard::queued("fab", &generation, "Fab", total);
    status(State(state)).await
}

async fn pause(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    let _control = CONTROL.lock().await;
    cancel();
    db::call(&state.pool, |c| {
        let tx = db::transaction(c, "fab::mod::pause")?;
        let mut a = load(&tx)?;
        a.enabled = false;
        a.running = false;
        a.current = None;
        a.generation = uuid::Uuid::new_v4().to_string();
        save(&tx, &a)?;
        tx.commit()?;
        Ok(())
    })
    .await?;
    status(State(state)).await
}

async fn disconnect(State(state): State<AppState>, Extension(who): Extension<Who>) -> ApiResult<Json<Value>> {
    who.person()?;
    let _control = CONTROL.lock().await;
    cancel();
    db::call(&state.pool, |c| {
        let tx = db::transaction(c, "fab::disconnect")?;
        let old = load(&tx)?;
        save(&tx, &Account { items: old.items, ..Account::default() })?;
        tx.commit()?;
        Ok(())
    })
    .await?;
    status(State(state)).await
}

/// One explicitly selected batch at a time. No recurring or startup imports.
pub(crate) async fn keep_synced(state: AppState) {
    if let Ok(a) = read(&state).await {
        let _ = change(&state, a.generation, |a| {
            if a.enabled || a.running {
                a.problem = Some(tr!("upload-interrupted"));
            }
            a.enabled = false;
            a.selection = wizard::Selection::default();
            a.running = false;
            a.current = None;
        })
        .await;
    }
    loop {
        tokio::time::sleep(Duration::from_secs(3)).await;
        let control = CONTROL.lock().await;
        let Ok(mut account) = read(&state).await else { continue };
        if !account.enabled || account.session.is_none() || account.selection.items.is_empty() {
            continue;
        }
        let cancel = CANCEL.lock().unwrap_or_else(PoisonError::into_inner).clone();
        let generation = account.generation.clone();
        let started = change(&state, generation.clone(), |a| {
            a.running = true;
            a.current = None;
            a.done = 0;
            a.total = a.selection.items.len();
            a.imported = 0;
            a.skipped = 0;
            a.failed = 0;
            a.problem = None;
            a.results.clear();
        })
        .await;
        if started.is_err() {
            continue;
        }
        let progress = wizard::begin("fab", &account.generation, "Fab", account.selection.items.len());
        drop(control);
        let result = wizard::STORE.scope(std::sync::Arc::clone(&progress), run(&state, &mut account, &cancel)).await;
        let canceled = cancel.is_cancelled(); // spelling: allow (Tokio API)
        let failed = result.is_err() && !canceled;
        let problem = if canceled { None } else { result.as_ref().err().map(wizard::problem) };
        if !canceled {
            wizard::report(&state, "fab", "batch", "Fab", problem.as_deref()).await;
        }
        if let Some(problem) = &problem {
            tracing::warn!(issue_scope = "library", error = %problem, "store import could not finish");
        }
        if let Err(error) = change(&state, generation, move |a| {
            a.running = false;
            a.current = None;
            a.enabled = false;
            a.selection = wizard::Selection::default();
            if failed {
                a.problem = Some(format!("{} {}", tr!("fab-sync-failed"), problem.unwrap_or_default()));
            }
            if !failed && !canceled {
                a.last_sync = Some(db::now());
            }
        })
        .await
        {
            tracing::error!(error=%error, "couldn't finish store import status");
        }
        drop(progress);
    }
}

async fn run(state: &AppState, account: &mut Account, cancel: &CancellationToken) -> Result<()> {
    refresh(state, account).await?;
    let session = account.session.as_ref().context("Fab is disconnected")?;
    let items = client::library(session, cancel).await?;
    let items: BTreeMap<_, _> =
        items.into_iter().map(|i| (format!("{}:{}", i.asset_namespace, i.asset_id), i)).collect();
    let selected = account.selection.clone();
    let total = selected.items.len();
    change(state, account.generation.clone(), move |a| a.total = total).await?;
    for (index, id) in selected.items.iter().enumerate() {
        let item = items.get(id);
        anyhow::ensure!(!cancel.is_cancelled(), "canceled"); // spelling: allow (Tokio API)
        refresh(state, account).await?;
        let title = item.map_or_else(|| id.clone(), |i| i.title.clone());
        wizard::item(&title, index);
        change(state, account.generation.clone(), move |a| {
            a.current = Some(title.clone());
            a.done = index;
        })
        .await?;
        let result = match item {
            Some(item) => import(state, account, item, cancel, selected.force(id)).await,
            None => Err(anyhow::anyhow!("item is no longer available")),
        };
        anyhow::ensure!(!cancel.is_cancelled(), "canceled"); // spelling: allow (Tokio API)
        let problem = result.as_ref().err().map(wizard::problem);
        let (imported, skipped, failed) = match result {
            Ok(true) => (1, 0, 0),
            Ok(false) => (0, 1, 0),
            Err(_) => {
                tracing::warn!(issue_scope = "library", item = %id, error = %problem.as_deref().unwrap_or_default(), "Fab item could not be imported");
                (0, 0, 1)
            }
        };
        wizard::item_done(index + 1);
        wizard::report(state, "fab", id, &item.map_or_else(|| id.clone(), |i| i.title.clone()), problem.as_deref())
            .await;
        let outcome = wizard::Outcome {
            problem,
            id: id.clone(),
            title: item.map_or_else(|| id.clone(), |i| i.title.clone()),
            state: if failed > 0 {
                "failed"
            } else if imported > 0 {
                "queued"
            } else {
                "skipped"
            }
            .into(),
        };
        change(state, account.generation.clone(), move |a| {
            a.done = index + 1;
            a.results.push(outcome);
            a.imported += imported;
            a.skipped += skipped;
            a.failed += failed;
            if failed > 0 {
                a.problem = Some(tr!("fab-sync-failed"));
            }
        })
        .await?;
    }
    Ok(())
}

async fn refresh(state: &AppState, account: &mut Account) -> Result<()> {
    let _session = SESSION.lock().await;
    let latest = read(state).await?;
    anyhow::ensure!(latest.generation == account.generation, "Fab connection changed");
    account.session = latest.session;
    let session = account.session.as_ref().context("Fab is disconnected")?;
    if session.expires_at > now() + 300 {
        return Ok(());
    }
    let session = client::exchange("refresh_token", &session.refresh_token).await?;
    anyhow::ensure!(
        session.account_id == account.session.as_ref().context("Fab is disconnected")?.account_id,
        "account changed"
    );
    account.session = Some(session.clone());
    change(state, account.generation.clone(), move |a| a.session = Some(session)).await
}

pub(crate) async fn editor_website_code(state: &AppState) -> Result<String> {
    let mut account = read(state).await?;
    refresh(state, &mut account)
        .await
        .context("Connect Epic in Settings → Adding packs → Fab to download Unreal Editor")?;
    client::website_code(account.session.as_ref().context("Epic is disconnected")?).await
}

async fn import(
    state: &AppState,
    account: &mut Account,
    item: &client::Item,
    cancel: &CancellationToken,
    force: bool,
) -> Result<bool> {
    let key = format!("{}:{}", item.asset_namespace, item.asset_id);
    let lookup_key = key.clone();
    let previous = db::call(&state.pool, move |c| wizard::previous(c, "fab", &lookup_key)).await?;
    if !force && (account.items.contains_key(&key) || previous.is_some()) {
        return Ok(false);
    }
    let Some(version) = item.latest() else { return Ok(false) };
    let session = account.session.as_ref().context("Fab is disconnected")?;
    let build = client::manifest(session, item, &version.artifact_id).await?;
    let revision = format!("{}:{}:native-r{}", version.artifact_id, build.version, hoard_unreal::convert::REVISION);
    let replacement = account.items.get(&key).and_then(|p| p.pack.clone()).or(previous);
    let pack = uuid::Uuid::new_v4().to_string();
    let staging = state.cfg.staging_dir().join(&pack);
    tokio::fs::create_dir_all(&staging).await?;
    let result =
        download::pack(&build, &staging, state.settings.get().max_expand_mb.saturating_mul(1 << 20), cancel).await;
    let (kept, skipped) = match result {
        Ok(counts) => counts,
        Err(e) => {
            tokio::fs::remove_dir_all(&staging).await.ok();
            return Err(e);
        }
    };
    let canceled = cancel.is_cancelled(); // spelling: allow (Tokio API)
    if canceled {
        tokio::fs::remove_dir_all(&staging).await.ok();
        bail!("canceled");
    }
    let entry = Imported { build: revision, pack: (kept > 0).then(|| pack.clone()), skipped_files: skipped };
    if kept == 0 {
        tokio::fs::remove_dir_all(&staging).await.ok();
    }
    let generation = account.generation.clone();
    let key2 = key.clone();
    let mut entry2 = entry.clone();
    let title = item.title.clone();
    let url = item.url.clone();
    let description = item.description.clone();
    wizard::phase("handoff");
    let committed = db::call(&state.pool, move |c| {
        let tx = db::transaction(c, "fab::mod::import")?;
        let mut a = load(&tx)?;
        anyhow::ensure!(a.generation == generation && a.enabled, "Fab sync stopped");
        if kept > 0 {
            let replacing = wizard::replacement(&tx, replacement.as_deref())?;
            let target = replacing.as_deref().unwrap_or(&pack);
            if replacing.is_none() {
            tx.execute("INSERT INTO packs (id, name, status, source, files_total, created_at) VALUES (?1, ?2, 'ingesting', ?3, ?4, ?5)",
                rusqlite::params![pack, title, format!("fab:{key2}"), kept as i64, db::now()])?;
            tx.execute("INSERT INTO pack_context (pack_id, store, store_url, store_text) VALUES (?1, 'Fab', ?2, ?3)", rusqlite::params![pack, url, description])?;
            }
            tx.execute("INSERT INTO settings (key, value) VALUES (?1, ?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value", [format!("fab_pack:{target}"), json!({"item": key2, "build": entry2.build}).to_string()])?;
            db::enqueue(&tx, crate::jobs::INGEST, Some(target), &json!({"auto_name": false,"from":pack,"store_replace":replacing.is_some()}))?;
            entry2.pack = Some(target.to_owned());
        }
        a.items.insert(key2, entry2);
        save(&tx, &a)?;
        tx.commit()?;
        Ok(())
    }).await;
    if let Err(error) = committed {
        tokio::fs::remove_dir_all(&staging).await.ok();
        return Err(error);
    }
    account.items = read(state).await?.items;
    state.wake.notify_one();
    Ok(kept > 0)
}

/// A durable marker made by the importer, not a caller-supplied pack source string.
pub(crate) fn is_import(c: &Connection, pack: &str) -> Result<bool> {
    Ok(c.query_row(
        "SELECT EXISTS(SELECT 1 FROM settings WHERE key IN (?1, ?2))",
        [format!("fab_pack:{pack}"), format!("store_pack:{pack}")],
        |r| r.get(0),
    )?)
}

/// Once the editor has answered every pending export, retain only portable results. Original hashes and
/// converter provenance in `asset_origin` survive releasing the source blobs.
pub(crate) fn finish_pack(c: &mut Connection, pack: &str) -> Result<bool> {
    if !is_import(c, pack)? {
        return Ok(false);
    }
    let pending: bool = c.query_row("SELECT EXISTS(SELECT 1 FROM unreal_status u JOIN assets a ON a.id = u.asset_id WHERE a.pack_id = ?1 AND u.status = 'needs_editor')", [pack], |r| r.get(0))?;
    if pending {
        return Ok(false);
    }
    let tx = db::transaction(c, "fab::mod::finish_pack")?;
    tx.execute(
        "DELETE FROM assets WHERE pack_id = ?1 AND ext IN ('uasset', 'umap', 'uexp', 'ubulk', 'uptnl')",
        [pack],
    )?;
    tx.execute(
        "UPDATE asset_origin SET blob_hash = NULL WHERE ext IN ('uasset', 'umap') AND asset_id IN (SELECT id FROM assets WHERE pack_id = ?1)",
        [pack],
    )?;
    let empty: bool = tx.query_row(
        "SELECT NOT EXISTS(SELECT 1 FROM assets WHERE pack_id = ?1 AND kind NOT IN ('document', 'other'))",
        [pack],
        |r| r.get(0),
    )?;
    if empty {
        crate::stores::forget_empty(&tx, pack)?;
        db::delete_pack_in(&tx, pack)?;
        let mut a = load(&tx)?;
        for entry in a.items.values_mut().filter(|entry| entry.pack.as_deref() == Some(pack)) {
            entry.pack = None;
        }
        save(&tx, &a)?;
    }
    tx.commit()?;
    Ok(empty)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn library() -> Connection {
        let c = db::test_library();
        c.execute_batch("INSERT INTO packs (id, name, status, source, created_at) VALUES ('p', 'Fab pack', 'ready', 'fab:test', 'x');
            INSERT INTO blobs (hash, size, created_at) VALUES ('source', 1, 'x'), ('portable', 1, 'x');
            INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, meta, created_at, updated_at) VALUES
            ('texture', 'p', 'portable', 'T.png', 'T', 'png', 'texture', '{}', 'x', 'x'),
            ('mesh', 'p', 'source', 'M.uasset', 'M', 'uasset', 'model', '{}', 'x', 'x'),
            ('skeleton', 'p', 'source', 'S.uasset', 'S', 'uasset', 'other', '{}', 'x', 'x');
            INSERT INTO asset_origin (asset_id, path, ext, blob_hash, orig_hash, method, converter, converted_at)
            VALUES ('texture', 'T.uasset', 'uasset', 'source', 'source', 'native', 'hoard-unreal test', 'x');").unwrap();
        c
    }

    #[test]
    fn worker_dependencies_survive_until_every_export_is_resolved() {
        let mut c = library();
        c.execute("INSERT INTO settings (key, value) VALUES ('fab_pack:p', '{}')", []).unwrap();
        crate::extract::set_status(&c, "mesh", "needs_editor", Some("StaticMesh"), "export").unwrap();
        assert!(!finish_pack(&mut c, "p").unwrap());
        let count = |c: &Connection| c.query_row("SELECT COUNT(*) FROM assets", [], |r| r.get::<_, i64>(0)).unwrap();
        assert_eq!(count(&c), 3);
        crate::extract::set_status(&c, "mesh", "failed", Some("StaticMesh"), "not exportable").unwrap();
        assert!(!finish_pack(&mut c, "p").unwrap());
        assert_eq!(count(&c), 1);
        let origin: (Option<String>, String, String) = c
            .query_row("SELECT blob_hash, orig_hash, converter FROM asset_origin WHERE asset_id = 'texture'", [], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?))
            })
            .unwrap();
        assert_eq!(origin, (None, "source".into(), "hoard-unreal test".into()));
    }

    #[test]
    fn partial_worker_replacements_keep_sources_even_when_the_worker_requests_discard() {
        let mut c = library();
        c.execute("INSERT INTO settings (key, value) VALUES ('fab_pack:p', '{}')", []).unwrap();
        crate::extract::set_status(&c, "skeleton", "needs_editor", Some("AnimSequence"), "export").unwrap();
        let tx = db::transaction(
            &c,
            "fab::mod::partial_worker_replacements_keep_sources_even_when_the_worker_requests_discard",
        )
        .unwrap();
        let blob = crate::blobs::StoredBlob { hash: "exported".into(), size: 1 };
        let origin = crate::extract::Origin { method: "editor", ..crate::extract::Origin::default() };
        assert!(crate::extract::replace_asset(&tx, "mesh", &blob, "fbx", &origin, false).unwrap());
        tx.commit().unwrap();
        assert!(!finish_pack(&mut c, "p").unwrap());
        let kept: Option<String> =
            c.query_row("SELECT blob_hash FROM asset_origin WHERE asset_id = 'mesh'", [], |r| r.get(0)).unwrap();
        assert_eq!(kept.as_deref(), Some("source"));
    }

    /// Sounds back from the editor are read by themselves, not with the thousands of files around them. A model is
    /// read with its pack.
    #[test]
    fn only_the_sounds_that_came_back_are_read_again() {
        let c = library();
        let replace = |id: &str, hash: &str, ext: &str| {
            let tx = db::transaction(&c, "fab::mod::only_the_sounds_that_came_back_are_read_again").unwrap();
            let blob = crate::blobs::StoredBlob { hash: hash.into(), size: 1 };
            let origin = crate::extract::Origin { method: "editor", ..crate::extract::Origin::default() };
            assert!(crate::extract::replace_asset(&tx, id, &blob, ext, &origin, true).unwrap());
            tx.commit().unwrap();
        };
        let queued = || -> Vec<Value> {
            c.prepare("SELECT payload FROM jobs WHERE kind = 'retag' AND status = 'queued' ORDER BY id")
                .unwrap()
                .query_map([], |r| r.get::<_, String>(0))
                .unwrap()
                .map(|p| serde_json::from_str(&p.unwrap()).unwrap())
                .collect()
        };
        assert!(!crate::extract::reread_replaced(&c, "p").unwrap());
        assert_eq!(queued(), [] as [Value; 0]);
        replace("skeleton", "sound", "wav");
        assert!(crate::extract::reread_replaced(&c, "p").unwrap());
        assert_eq!(queued(), [json!({ "assets": ["skeleton"], "then_llm": false })]);
        replace("mesh", "model", "fbx");
        assert!(crate::extract::reread_replaced(&c, "p").unwrap());
        assert_eq!(queued()[1..], [json!({ "then_llm": false })]);
    }

    #[test]
    fn worker_queue_pages_past_unresolved_exports_and_waits_for_native_conversion() {
        let c = library();
        for id in ["mesh", "skeleton"] {
            crate::extract::set_status(&c, id, "needs_editor", Some("StaticMesh"), "export").unwrap();
        }
        assert_eq!(crate::extract::pending(&c, 1, 0).unwrap()[0].asset_id, "mesh");
        assert_eq!(crate::extract::pending(&c, 1, 1).unwrap()[0].asset_id, "skeleton");
        assert!(crate::extract::pending(&c, 1, 2).unwrap().is_empty());
        db::enqueue(&c, crate::jobs::UNREAL, Some("p"), &json!({})).unwrap();
        assert!(crate::extract::pending(&c, 500, 0).unwrap().is_empty());
    }

    #[test]
    fn caller_source_is_not_authority_to_discard_packages() {
        let mut c = library();
        assert!(!is_import(&c, "p").unwrap());
        assert!(!finish_pack(&mut c, "p").unwrap());
        assert_eq!(c.query_row("SELECT COUNT(*) FROM assets", [], |r| r.get::<_, i64>(0)).unwrap(), 3);
    }

    #[test]
    fn empty_fab_packs_are_removed_and_the_build_is_remembered_as_skipped() {
        let mut c = library();
        c.execute("INSERT INTO settings (key, value) VALUES ('fab_pack:p', '{}')", []).unwrap();
        c.execute("UPDATE assets SET kind = 'document', ext = 'txt', path = 'README.txt' WHERE id = 'texture'", [])
            .unwrap();
        let mut account = Account::default();
        account
            .items
            .insert("asset".into(), Imported { build: "build-1".into(), pack: Some("p".into()), skipped_files: 2 });
        save(&c, &account).unwrap();
        assert!(finish_pack(&mut c, "p").unwrap());
        assert!(db::get_pack(&c, "p").unwrap().is_none());
        assert!(load(&c).unwrap().items["asset"].pack.is_none());
    }
    #[test]
    fn other_store_imports_use_the_same_unreal_cleanup_and_provenance() {
        let mut c = library();
        c.execute("INSERT INTO settings(key,value) VALUES ('store_pack:p','{}')", []).unwrap();
        assert!(is_import(&c, "p").unwrap());
        assert!(!finish_pack(&mut c, "p").unwrap());
        assert_eq!(
            c.query_row("SELECT COUNT(*) FROM assets WHERE pack_id='p'", [], |r| r.get::<_, i64>(0)).unwrap(),
            1
        );
        let record: (String, Option<String>, String) = c
            .query_row("SELECT orig_hash,blob_hash,converter FROM asset_origin WHERE asset_id='texture'", [], |r| {
                Ok((r.get(0)?, r.get(1)?, r.get(2)?))
            })
            .unwrap();
        assert_eq!(record, ("source".into(), None, "hoard-unreal test".into()));
    }
}
