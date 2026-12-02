//! Manual store imports. Saved connections and history belong to the shared library.
mod http;
mod providers;
pub(crate) mod wizard;

use crate::{
    AppState,
    auth::Who,
    db,
    error::{ApiResult, AppError},
    i18n::tr,
};
use anyhow::{Result, bail, ensure};
use axum::{
    Extension, Json,
    extract::{Path, State},
};
use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::{
    collections::BTreeMap,
    sync::{LazyLock, Mutex, PoisonError},
    time::Duration,
};
use tokio_util::sync::CancellationToken;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(rename_all = "lowercase")]
pub(crate) enum Store {
    Itch,
    Polyhaven,
    Ambientcg,
    Blenderkit,
    Unity,
}
impl Store {
    const ALL: [Self; 5] = [Self::Itch, Self::Polyhaven, Self::Ambientcg, Self::Blenderkit, Self::Unity];
    fn id(self) -> &'static str {
        match self {
            Self::Itch => "itch",
            Self::Polyhaven => "polyhaven",
            Self::Ambientcg => "ambientcg",
            Self::Blenderkit => "blenderkit",
            Self::Unity => "unity",
        }
    }
    fn name(self) -> &'static str {
        match self {
            Self::Itch => "itch.io",
            Self::Polyhaven => "Poly Haven",
            Self::Ambientcg => "ambientCG",
            Self::Blenderkit => "BlenderKit",
            Self::Unity => "Unity Asset Store",
        }
    }
    fn key(self) -> String {
        format!("store_account:{}", self.id())
    }
    fn needs_token(self) -> bool {
        matches!(self, Self::Itch | Self::Blenderkit)
    }
}

#[derive(Clone, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(default)]
pub(crate) struct Options {
    resolution: u32,
    models: bool,
    materials: bool,
    hdris: bool,
    folder: String,
}
impl Default for Options {
    fn default() -> Self {
        Self { resolution: 2, models: true, materials: true, hdris: true, folder: String::new() }
    }
}
#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
struct Account {
    generation: String,
    token: String,
    connected: bool,
    enabled: bool,
    options: Options,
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
    revision: String,
    pack: Option<String>,
}
static CONTROL: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
static CANCEL: LazyLock<Mutex<BTreeMap<Store, CancellationToken>>> = LazyLock::new(|| Mutex::new(BTreeMap::new()));
fn cancel(store: Store) {
    wizard::cancel(store.id());
    let mut tokens = CANCEL.lock().unwrap_or_else(PoisonError::into_inner);
    if let Some(old) = tokens.insert(store, CancellationToken::new()) {
        old.cancel();
    }
}
fn load(c: &Connection, store: Store) -> Result<Account> {
    let value: Option<String> =
        c.query_row("SELECT value FROM settings WHERE key=?1", [store.key()], |r| r.get(0)).optional()?;
    let Some(value) = value else { return Ok(Account::default()) };
    let mut value: Value = serde_json::from_str(&value)?;
    crate::secrets::open(&mut value, &["token"]);
    let mut a: Account = serde_json::from_value(value)?;
    if store.needs_token() && a.token.is_empty() {
        a.connected = false;
        a.enabled = false;
    }
    Ok(a)
}
fn save(c: &Connection, store: Store, a: &Account) -> Result<()> {
    let mut value = serde_json::to_value(a)?;
    crate::secrets::seal(&mut value, &["token"])?;
    c.execute(
        "INSERT INTO settings(key,value) VALUES (?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value",
        [store.key(), value.to_string()],
    )?;
    Ok(())
}
async fn read(state: &AppState, store: Store) -> Result<Account> {
    db::call(&state.pool, move |c| load(c, store)).await
}
async fn change<F>(state: &AppState, store: Store, generation: String, f: F) -> Result<()>
where
    F: FnOnce(&mut Account) + Send + 'static,
{
    db::call(&state.pool, move |c| {
        let tx = db::transaction(c, "stores::mod::change")?;
        let mut a = load(&tx, store)?;
        if a.generation == generation {
            f(&mut a);
            save(&tx, store, &a)?;
        }
        tx.commit()?;
        Ok(())
    })
    .await
}
fn view(store: Store, a: &Account) -> Value {
    let mut options = a.options.clone();
    if store == Store::Unity && options.folder.is_empty() {
        options.folder = providers::unity_default();
    }
    json!({"id":store, "name":store.name(), "connected":a.connected, "enabled":a.enabled,
        "results":a.results, "progress":wizard::view(store.id()), "options":options, "running":a.running, "current":a.current, "done":a.done, "total":a.total,
        "last_sync":a.last_sync, "imported":a.imported, "skipped":a.skipped, "failed":a.failed, "problem":a.problem})
}
pub(crate) fn operations() -> Vec<crate::catalog::Operation> {
    use crate::catalog::Access::Admin;
    vec![
        Admin.get("/api/admin/stores", status).named("get_store_sync", "Account and catalog import progress; credentials are never returned."),
        Admin.post("/api/admin/stores/{store}/connect", connect).named("connect_store", "Connect itch.io or BlenderKit with an API key, enable a public catalog, or import a Unity cache folder.").limit(16384).for_people("store credentials and local folders are entered by the person using Hoard"),
        Admin.post("/api/admin/stores/{store}/library", library).named("store_library", "List available items with prior import hints; does not download assets."),
        Admin.post("/api/admin/stores/{store}/import", sync_now).named("import_store", "Import only the selected items, optionally replacing explicitly selected prior imports.").limit(4 << 20),
        Admin.post("/api/admin/stores/{store}/pause", pause).named("pause_store", "Stop store downloads; imported packs stay."),
        Admin.delete("/api/admin/stores/{store}", disconnect).named("disconnect_store", "Forget this connection; imported packs stay.").for_people("disconnecting a store is for the person using it"),
    ]
}
async fn status(State(state): State<AppState>) -> ApiResult<Json<Value>> {
    let values = db::call(&state.pool, |c| {
        Store::ALL.into_iter().map(|s| {
            let mut value = view(s, &load(c, s)?);
            let waiting: i64 = c.query_row("SELECT COUNT(*) FROM unreal_status u JOIN assets a ON a.id=u.asset_id JOIN settings m ON m.key='store_pack:' || a.pack_id WHERE u.status='needs_editor' AND json_extract(m.value,'$.store')=?1", [s.id()], |r| r.get(0))?;
            value["waiting_editor"] = json!(waiting);
            Ok(value)
        }).collect::<Result<Vec<_>>>()
    })
    .await?;
    Ok(Json(json!(values)))
}
#[derive(Deserialize, schemars::JsonSchema)]
struct Connect {
    #[serde(default)]
    token: String,
    #[serde(default)]
    options: Options,
}
async fn connect(
    State(state): State<AppState>,
    Path(store): Path<Store>,
    Extension(who): Extension<Who>,
    Json(mut input): Json<Connect>,
) -> ApiResult<Json<Value>> {
    who.person()?;
    if ![1, 2, 4, 8].contains(&input.options.resolution)
        || !(input.options.models || (store != Store::Blenderkit && input.options.materials) || input.options.hdris)
    {
        return Err(AppError::bad_request(tr!("stores-invalid")));
    }
    input.token = input.token.trim().to_owned();
    if input.token.is_empty() && store.needs_token() {
        input.token = read(&state, store).await?.token;
    }
    if store.needs_token()
        && (input.token.is_empty() || input.token.len() > 8192 || input.token.chars().any(char::is_whitespace))
    {
        return Err(AppError::bad_request(tr!("stores-invalid")));
    }
    if store == Store::Unity {
        if input.options.folder.is_empty() {
            input.options.folder = providers::unity_default();
        }
        let folder = std::path::PathBuf::from(&input.options.folder);
        if !folder.is_absolute() {
            return Err(AppError::bad_request(tr!("error-folder-full-path")));
        }
        if !folder.is_dir() {
            return Err(AppError::bad_request(tr!("error-folder-missing", path = input.options.folder)));
        }
        input.options.folder = std::fs::canonicalize(folder)?.to_string_lossy().into_owned();
    }
    providers::validate(store, &input.token).await.map_err(|_| AppError::bad_request(tr!("stores-connect-failed")))?;
    if !store.needs_token() {
        input.token.clear();
    }
    let _control = CONTROL.lock().await;
    cancel(store);
    db::call(&state.pool, move |c| {
        let tx = db::transaction(c, "stores::mod::connect")?;
        let old = load(&tx, store)?;
        save(
            &tx,
            store,
            &Account {
                generation: uuid::Uuid::new_v4().to_string(),
                token: input.token,
                connected: true,
                enabled: false,
                options: input.options,
                items: old.items,
                ..Account::default()
            },
        )?;
        tx.commit()?;
        Ok(())
    })
    .await?;
    status(State(state)).await
}
async fn library(State(state): State<AppState>, Path(store): Path<Store>) -> ApiResult<Json<Value>> {
    let a = read(&state, store).await?;
    if !a.connected || a.enabled || a.running {
        return Err(AppError::bad_request(tr!("stores-sync-failed")));
    }
    let _activity =
        crate::activity::start("store_catalog", format!("{} · {}", store.name(), tr!("store-phase-catalog")), None);
    let items = providers::library(store, &a.token, &a.options)
        .await
        .map_err(|_| AppError::bad_request(tr!("stores-sync-failed")))?;
    let entries = db::call(&state.pool, move |c| {
        wizard::entries(
            c,
            store.id(),
            items.into_iter().map(|i| {
                let receipt = a.items.get(&i.id).map(|p| wizard::Receipt { pack: p.pack.clone() });
                (i.id, i.title, receipt)
            }),
        )
    })
    .await?;
    Ok(Json(json!(entries)))
}
async fn sync_now(
    State(state): State<AppState>,
    Path(store): Path<Store>,
    Json(selection): Json<wizard::Selection>,
) -> ApiResult<Json<Value>> {
    selection.validate().map_err(|e| AppError::bad_request(e.to_string()))?;
    let _control = CONTROL.lock().await;
    let (generation, total) = db::call(&state.pool, move |c| {
        let tx = db::transaction(c, "stores::select")?;
        let mut a = load(&tx, store)?;
        ensure!(a.connected && !a.enabled && !a.running, "store is disconnected or busy");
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
        save(&tx, store, &a)?;
        tx.commit()?;
        Ok((a.generation, a.total))
    })
    .await?;
    cancel(store);
    wizard::queued(store.id(), &generation, store.name(), total);
    status(State(state)).await
}
async fn pause(State(state): State<AppState>, Path(store): Path<Store>) -> ApiResult<Json<Value>> {
    let _control = CONTROL.lock().await;
    cancel(store);
    db::call(&state.pool, move |c| {
        let tx = db::transaction(c, "stores::pause")?;
        let mut a = load(&tx, store)?;
        a.enabled = false;
        a.running = false;
        a.current = None;
        a.generation = uuid::Uuid::new_v4().to_string();
        save(&tx, store, &a)?;
        tx.commit()?;
        Ok(())
    })
    .await?;
    status(State(state)).await
}
async fn disconnect(
    State(state): State<AppState>,
    Path(store): Path<Store>,
    Extension(who): Extension<Who>,
) -> ApiResult<Json<Value>> {
    who.person()?;
    let _control = CONTROL.lock().await;
    cancel(store);
    db::call(&state.pool, move |c| {
        let tx = db::transaction(c, "stores::disconnect")?;
        let old = load(&tx, store)?;
        save(&tx, store, &Account { items: old.items, ..Account::default() })?;
        tx.commit()?;
        Ok(())
    })
    .await?;
    status(State(state)).await
}

pub(crate) fn keep_synced(state: &AppState) {
    for store in Store::ALL {
        tokio::spawn(worker(std::sync::Arc::clone(state), store));
    }
}
async fn worker(state: AppState, store: Store) {
    if let Ok(a) = read(&state, store).await {
        let _ = change(&state, store, a.generation, |a| {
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
        let Ok(mut a) = read(&state, store).await else { continue };
        if !a.connected || !a.enabled || a.selection.items.is_empty() {
            continue;
        }
        let token = CANCEL.lock().unwrap_or_else(PoisonError::into_inner).entry(store).or_default().clone();
        if change(&state, store, a.generation.clone(), |a| {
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
        .await
        .is_err()
        {
            continue;
        }
        let progress = wizard::begin(store.id(), &a.generation, store.name(), a.selection.items.len());
        drop(control);
        let result = wizard::STORE.scope(std::sync::Arc::clone(&progress), run(&state, store, &mut a, &token)).await;
        let canceled = token.is_cancelled(); // spelling: allow (Tokio API)
        let failed = result.is_err() && !canceled;
        let problem = if canceled { None } else { result.as_ref().err().map(wizard::problem) };
        if !canceled {
            wizard::report(&state, store.id(), "batch", store.name(), problem.as_deref()).await;
        }
        if let Some(problem) = &problem {
            tracing::warn!(issue_scope = "library", error = %problem, "store import could not finish");
        }
        if let Err(error) = change(&state, store, a.generation, move |a| {
            a.running = false;
            a.current = None;
            a.enabled = false;
            a.selection = wizard::Selection::default();
            if failed {
                a.problem = Some(format!("{} {}", tr!("stores-sync-failed"), problem.unwrap_or_default()));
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
async fn run(state: &AppState, store: Store, a: &mut Account, cancel: &CancellationToken) -> Result<()> {
    let items = tokio::select! { () = cancel.cancelled() => bail!("canceled"), r = providers::library(store, &a.token, &a.options) => r? }; // spelling: allow (Tokio API)
    let items: BTreeMap<_, _> = items.into_iter().map(|i| (i.id.clone(), i)).collect();
    let selected = a.selection.clone();
    let total = selected.items.len();
    change(state, store, a.generation.clone(), move |a| a.total = total).await?;
    for (index, id) in selected.items.iter().enumerate() {
        let item = items.get(id);
        ensure!(!cancel.is_cancelled(), "canceled"); // spelling: allow (Tokio API)
        let title = item.map_or_else(|| id.clone(), |i| i.title.clone());
        wizard::item(&title, index);
        change(state, store, a.generation.clone(), move |a| {
            a.current = Some(title.clone());
            a.done = index;
        })
        .await?;
        let result = match item {
            Some(item) => import(state, store, a, item, cancel, selected.force(id)).await,
            None => Err(anyhow::anyhow!("item is no longer available")),
        };
        ensure!(!cancel.is_cancelled(), "canceled"); // spelling: allow (Tokio API)
        let problem = result.as_ref().err().map(wizard::problem);
        let (imported, skipped, failed) = match result {
            Ok(true) => (1, 0, 0),
            Ok(false) => (0, 1, 0),
            Err(_) => {
                tracing::warn!(issue_scope = "library", error = %problem.as_deref().unwrap_or_default(), store = store.id(), item = %id, "Store item could not be imported");
                (0, 0, 1)
            }
        };
        wizard::item_done(index + 1);
        wizard::report(
            state,
            store.id(),
            id,
            &item.map_or_else(|| id.clone(), |i| i.title.clone()),
            problem.as_deref(),
        )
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
        change(state, store, a.generation.clone(), move |a| {
            a.done = index + 1;
            a.results.push(outcome);
            a.imported += imported;
            a.skipped += skipped;
            a.failed += failed;
            if failed > 0 {
                a.problem = Some(tr!("stores-sync-failed"));
            }
        })
        .await?;
    }
    Ok(())
}
async fn import(
    state: &AppState,
    store: Store,
    a: &mut Account,
    item: &providers::Item,
    cancel: &CancellationToken,
    force: bool,
) -> Result<bool> {
    let key = format!("{}:{}", store.id(), item.id);
    let id = item.id.clone();
    let previous = db::call(&state.pool, move |c| wizard::previous(c, store.id(), &id)).await?;
    if !force && (a.items.contains_key(&item.id) || previous.is_some()) {
        return Ok(false);
    }
    let item = tokio::select! { () = cancel.cancelled() => bail!("canceled"), r = providers::resolve(store, &a.token, item) => r? }; // spelling: allow (Tokio API)
    let item = &item;
    let variant = if matches!(store, Store::Itch | Store::Unity) {
        String::new()
    } else {
        format!(":{}:{}:{}:{}", a.options.resolution, a.options.models, a.options.materials, a.options.hdris)
    };
    let revision = format!("{}:r1:native-r{}{variant}", item.revision, hoard_unreal::convert::REVISION);
    let replacement = a.items.get(&item.id).and_then(|p| p.pack.clone()).or(previous);
    let pack = uuid::Uuid::new_v4().to_string();
    let staging = state.cfg.staging_dir().join(&pack);
    tokio::fs::create_dir_all(&staging).await?;
    let max = state.settings.get().max_expand_mb.saturating_mul(1 << 20);
    let result = async {
        if store == Store::Unity {
            // Tokio's local copy can continue in a blocking thread after its future is dropped.
            // Let it settle before cancellation removes the staging directory.
            providers::download(store, &a.token, &a.options, item, &staging, max).await?;
        } else {
            tokio::select! { () = cancel.cancelled() => bail!("canceled"), r = providers::download(store, &a.token, &a.options, item, &staging, max) => r? }; // spelling: allow (Tokio API)
        }
        ensure!(!cancel.is_cancelled(), "canceled"); // spelling: allow (Tokio API)
        wizard::phase("extract");
        let dir = staging.clone();
        let pid = pack.clone();
        // Wait for blocking extraction to finish before removing its directory on cancellation.
        let kept = crate::heavy::run("store-unpack", move || crate::ingest::prepare_store(&dir, max, &pid)).await??;
        ensure!(!cancel.is_cancelled(), "canceled"); // spelling: allow (Tokio API)
        Ok::<usize, anyhow::Error>(kept)
    }
    .await;
    let kept = match result {
        Ok(n) => n,
        Err(e) => {
            tokio::fs::remove_dir_all(&staging).await.ok();
            return Err(e);
        }
    };
    let entry = Imported { revision, pack: (kept > 0).then(|| pack.clone()) };
    let mut entry2 = entry.clone();
    let id = item.id.clone();
    let generation = a.generation.clone();
    let title = item.title.clone();
    let url = item.url.clone();
    let description = item.description.clone();
    wizard::phase("handoff");
    let committed = db::call(&state.pool, move |c| {
        let tx = db::transaction(c, "stores::mod::import")?;
        let mut account = load(&tx, store)?;
        ensure!(account.generation == generation && account.enabled, "store sync stopped");
        if kept > 0 {
            let replacing = wizard::replacement(&tx, replacement.as_deref())?;
            let target = replacing.as_deref().unwrap_or(&pack);
            if replacing.is_none() {
                tx.execute(
                "INSERT INTO packs(id,name,status,source,files_total,created_at) VALUES (?1,?2,'ingesting',?3,?4,?5)",
                rusqlite::params![pack, title, key, kept as i64, db::now()],
            )?;
                tx.execute(
                    "INSERT INTO pack_context(pack_id,store,store_url,store_text) VALUES (?1,?2,?3,?4)",
                    rusqlite::params![pack, store.name(), url, description],
                )?;
            }
            tx.execute(
                "INSERT INTO settings(key,value) VALUES (?1,?2) ON CONFLICT(key) DO UPDATE SET value=excluded.value",
                [
                    format!("store_pack:{target}"),
                    json!({"item":key,"revision":entry2.revision,"store":store}).to_string(),
                ],
            )?;
            db::enqueue(
                &tx,
                crate::jobs::INGEST,
                Some(target),
                &json!({"auto_name":false,"from":pack,"store_replace":replacing.is_some()}),
            )?;
            entry2.pack = Some(target.to_owned());
        }
        account.items.insert(id, entry2);
        save(&tx, store, &account)?;
        tx.commit()?;
        Ok(())
    })
    .await;
    if kept == 0 || committed.is_err() {
        tokio::fs::remove_dir_all(&staging).await.ok();
    }
    committed?;
    a.items = read(state, store).await?.items;
    state.wake.notify_one();
    Ok(kept > 0)
}

pub(crate) fn forget_empty(c: &Connection, pack: &str) -> Result<()> {
    for store in Store::ALL {
        let mut a = load(c, store)?;
        let mut changed = false;
        for item in a.items.values_mut().filter(|p| p.pack.as_deref() == Some(pack)) {
            item.pack = None;
            changed = true;
        }
        if changed {
            save(c, store, &a)?;
        }
    }
    Ok(())
}
/// Applied after archive extraction and before analysis. Keep dependencies and licenses, never engine scripts/scenes.
pub(crate) fn candidate(path: &str) -> bool {
    use hoard_core::AssetKind as K;
    let ext = crate::ingest::ext_of(path);
    if matches!(ext.as_str(), "uasset" | "uexp" | "ubulk" | "uptnl" | "bin" | "meta" | "txt" | "md" | "pdf" | "license")
    {
        return true;
    }
    matches!(
        K::from_ext(&ext),
        K::Texture | K::Vector | K::Audio | K::Model | K::Animation | K::Font | K::Material | K::Video
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn portable_assets_and_dependencies_survive_but_engine_logic_does_not() {
        for p in [
            "mesh.fbx",
            "mesh.bin",
            "texture.png.meta",
            "sound.wav",
            "license.txt",
            "material.mat",
            "T.uasset",
            "T.ubulk",
        ] {
            assert!(candidate(p), "{p}");
        }
        for p in [
            "scene.unity",
            "scene.umap",
            "logic.cs",
            "plugin.dll",
            "setup.exe",
            "model.prefab",
            "project.uproject",
            "shader.shader",
        ] {
            assert!(!candidate(p), "{p}");
        }
    }
    #[test]
    fn status_never_contains_credentials_and_empty_imports_stay_skipped() {
        let c = db::test_library();
        let mut a = Account { token: "secret-test-token".into(), connected: true, ..Account::default() };
        a.items.insert("asset".into(), Imported { revision: "1".into(), pack: Some("p".into()) });
        save(&c, Store::Itch, &a).unwrap();
        assert!(!view(Store::Itch, &a).to_string().contains("secret-test-token"));
        forget_empty(&c, "p").unwrap();
        assert!(load(&c, Store::Itch).unwrap().items["asset"].pack.is_none());
    }
    #[test]
    fn archives_keep_media_and_metadata_but_drop_code_and_scenes() {
        use std::io::Write as _;
        let dir = tempfile::tempdir().unwrap();
        let mut zip = zip::ZipWriter::new(std::fs::File::create(dir.path().join("pack.zip")).unwrap());
        for name in [
            "Assets/Texture.png",
            "Assets/Texture.png.meta",
            "Assets/Readme.txt",
            "Assets/Scene.unity",
            "Assets/Editor/Run.cs",
            "Assets/Plugin.dll",
        ] {
            zip.start_file(name, zip::write::SimpleFileOptions::default()).unwrap();
            zip.write_all(b"fixture").unwrap();
        }
        zip.finish().unwrap();
        assert_eq!(crate::ingest::prepare_store(dir.path(), 1024 * 1024, "test").unwrap(), 1);
        assert!(dir.path().join("pack/Assets/Texture.png").is_file());
        assert!(dir.path().join("pack/Assets/Texture.png.meta").is_file());
        assert!(!dir.path().join("pack/Assets/Scene.unity").exists());
        assert!(!dir.path().join("pack/Assets/Editor/Run.cs").exists());
        assert!(!dir.path().join("pack/Assets/Plugin.dll").exists());
        let empty = tempfile::tempdir().unwrap();
        std::fs::write(empty.path().join("code.cs"), "class Test {}").unwrap();
        assert_eq!(crate::ingest::prepare_store(empty.path(), 1000, "test").unwrap(), 0);
        std::fs::write(empty.path().join("broken.zip"), "not an archive").unwrap();
        assert!(crate::ingest::prepare_store(empty.path(), 1000, "test").is_err());
    }

    #[tokio::test]
    async fn unity_import_is_durable_deduplicated_and_cannot_commit_after_disconnect() {
        use std::sync::Arc;
        let dir = tempfile::tempdir().unwrap();
        let (cfg, pool) = crate::blobs::tests::setup(dir.path());
        let settings = crate::settings::Store::load(&cfg, &pool.get().unwrap()).unwrap();
        let blobs = crate::blobs::BlobStore::open(&cfg, pool.clone(), settings.get().s3.clone()).unwrap();
        let state = Arc::new(crate::Inner {
            cfg,
            pool,
            blobs,
            settings,
            wake: tokio::sync::Notify::new(),
            uploads_in_flight: Mutex::default(),
            http: reqwest::Client::new(),
            looks: crate::looks::Index::default(),
            pictures: crate::embed::Index::new(&crate::clip::SPEC),
            clip: crate::embed::Index::new(&crate::clip::CLIP_SPEC),
            clap: crate::embed::Index::new(&crate::clap::SPEC),
            sounds: crate::sounds::Index::default(),
            near_copies: crate::nearcopies::Cache::default(),
            skeletons: crate::animations::Skeletons::default(),
        });
        let cache = dir.path().join("unity");
        std::fs::create_dir(&cache).unwrap();
        let source = cache.join("Example.unitypackage");
        let gzip =
            flate2::write::GzEncoder::new(std::fs::File::create(&source).unwrap(), flate2::Compression::default());
        let mut tar = tar::Builder::new(gzip);
        for (name, bytes) in
            [("guid/pathname", b"Assets/Texture.png".as_slice()), ("guid/asset", b"texture-fixture".as_slice())]
        {
            let mut header = tar::Header::new_gnu();
            header.set_size(bytes.len() as u64);
            header.set_mode(0o644);
            header.set_cksum();
            tar.append_data(&mut header, name, bytes).unwrap();
        }
        tar.into_inner().unwrap().finish().unwrap();
        let old = std::time::SystemTime::now() - Duration::from_secs(120);
        std::fs::File::options()
            .write(true)
            .open(&source)
            .unwrap()
            .set_times(std::fs::FileTimes::new().set_modified(old))
            .unwrap();
        let mut account = Account {
            generation: "test".into(),
            connected: true,
            enabled: true,
            options: Options { folder: cache.to_string_lossy().into_owned(), ..Options::default() },
            ..Account::default()
        };
        save(&state.pool.get().unwrap(), Store::Unity, &account).unwrap();
        let items = providers::library(Store::Unity, "", &account.options).await.unwrap();
        assert_eq!(items.len(), 1);
        let token = CancellationToken::new();
        assert!(import(&state, Store::Unity, &mut account, &items[0], &token, false).await.unwrap());
        assert!(!import(&state, Store::Unity, &mut account, &items[0], &token, false).await.unwrap());
        let old_pack = account.items[&items[0].id].pack.clone().unwrap();
        let mut updated = items[0].clone();
        updated.revision = "new upstream version".into();
        assert!(!import(&state, Store::Unity, &mut account, &updated, &token, false).await.unwrap());
        // A selected reimport waits for the old pack's work instead of racing its conversion jobs.
        assert!(import(&state, Store::Unity, &mut account, &items[0], &token, true).await.is_err());
        state.pool.get().unwrap().execute("UPDATE jobs SET status='done'", []).unwrap();
        assert!(import(&state, Store::Unity, &mut account, &items[0], &token, true).await.unwrap());
        assert_eq!(account.items[&items[0].id].pack.as_deref(), Some(old_pack.as_str()));
        // A reconnect loses in-memory history, but the durable pack marker still prevents duplication.
        account.items.clear();
        assert!(!import(&state, Store::Unity, &mut account, &items[0], &token, false).await.unwrap());
        let mut fresh = items[0].clone();
        fresh.id = "another-package".into();
        save(&state.pool.get().unwrap(), Store::Unity, &Account::default()).unwrap();
        assert!(import(&state, Store::Unity, &mut account, &fresh, &token, false).await.is_err());
        assert!(source.is_file());
        let conn = state.pool.get().unwrap();
        assert_eq!(conn.query_row("SELECT COUNT(*) FROM packs", [], |r| r.get::<_, i64>(0)).unwrap(), 1);
        assert_eq!(std::fs::read_dir(state.cfg.staging_dir()).unwrap().count(), 2);
        // A canceled attempt never creates a pack, even if its original account is connected again.
        save(&conn, Store::Unity, &account).unwrap();
        token.cancel();
        assert!(import(&state, Store::Unity, &mut account, &fresh, &token, false).await.is_err());
        assert_eq!(conn.query_row("SELECT COUNT(*) FROM packs", [], |r| r.get::<_, i64>(0)).unwrap(), 1);
        drop(conn);
        let mut conn = state.pool.get().unwrap();
        db::delete_pack(&mut conn, &old_pack).unwrap();
        let token = CancellationToken::new();
        assert!(!import(&state, Store::Unity, &mut account, &items[0], &token, false).await.unwrap());
        assert!(import(&state, Store::Unity, &mut account, &items[0], &token, true).await.unwrap());
        assert_ne!(account.items[&items[0].id].pack.as_deref(), Some(old_pack.as_str()));
    }
}
