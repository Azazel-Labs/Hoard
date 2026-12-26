//! Explicit import selections and transient, credential-free progress.
use anyhow::{Result, ensure};
use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{Arc, LazyLock, Mutex, PoisonError, Weak},
    time::Instant,
};

#[derive(Clone, Default, Deserialize, Serialize, schemars::JsonSchema)]
pub(crate) struct Selection {
    pub items: Vec<String>,
    #[serde(default)]
    pub reimport: Vec<String>,
}
impl Selection {
    pub(crate) fn validate(&self) -> Result<()> {
        ensure!(!self.items.is_empty() && self.items.len() <= 20000, "select between 1 and 20000 items");
        let unique: BTreeSet<_> = self.items.iter().collect();
        ensure!(
            unique.len() == self.items.len() && self.items.iter().all(|id| !id.is_empty() && id.len() <= 1024),
            "invalid selection"
        );
        ensure!(self.reimport.iter().all(|id| unique.contains(id)), "reimport must be selected");
        Ok(())
    }
    pub(crate) fn force(&self, id: &str) -> bool {
        self.reimport.iter().any(|i| i == id)
    }
}

/// Markers survive pack deletion, and recover history written before the wizard existed.
pub(crate) fn previous(c: &Connection, store: &str, id: &str) -> Result<Option<String>> {
    let (prefix, key) =
        if store == "fab" { ("fab_pack:", id.to_owned()) } else { ("store_pack:", format!("{store}:{id}")) };
    Ok(c.query_row("SELECT substr(key, length(?1)+1) FROM settings WHERE key LIKE ?1 || '%' AND json_extract(value,'$.item')=?2 ORDER BY EXISTS(SELECT 1 FROM packs WHERE id=substr(settings.key,length(?1)+1)) DESC, key DESC LIMIT 1", rusqlite::params![prefix,key], |r| r.get(0)).optional()?)
}

#[derive(Clone, Serialize)]
pub(crate) struct Entry {
    pub id: String,
    pub title: String,
    pub imported: bool,
    pub pack: Option<String>,
}
pub(crate) struct Receipt {
    pub pack: Option<String>,
}

pub(crate) fn entries(
    c: &Connection,
    store: &str,
    items: impl IntoIterator<Item = (String, String, Option<Receipt>)>,
) -> Result<Vec<Entry>> {
    let prefix = if store == "fab" { "fab_pack:" } else { "store_pack:" };
    // Read receipts once, outside a write transaction, rather than scan settings once per catalog item.
    let mut stmt = c.prepare("SELECT substr(key,length(?1)+1),json_extract(value,'$.item') FROM settings WHERE key LIKE ?1 || '%' ORDER BY key")?;
    let rows = stmt.query_map([prefix], |r| Ok((r.get::<_, String>(0)?, r.get::<_, Option<String>>(1)?)))?;
    let mut markers = BTreeMap::new();
    let mut packs_stmt = c.prepare("SELECT id FROM packs")?;
    let packs: BTreeSet<String> = packs_stmt.query_map([], |r| r.get(0))?.collect::<rusqlite::Result<_>>()?;
    for row in rows {
        let (pack, key) = row?;
        if let Some(key) = key {
            let existing: Option<&String> = markers.get(&key);
            if existing.is_none_or(|old| !packs.contains(old)) || packs.contains(&pack) {
                markers.insert(key, pack);
            }
        }
    }
    Ok(items
        .into_iter()
        .map(|(id, title, receipt)| {
            let key = if store == "fab" { id.clone() } else { format!("{store}:{id}") };
            let marker = markers.get(&key).cloned();
            let imported = receipt.is_some() || marker.is_some();
            let pack =
                receipt.and_then(|p| p.pack).filter(|p| packs.contains(p)).or(marker.filter(|p| packs.contains(p)));
            Entry { id, title, imported, pack }
        })
        .collect())
}
#[cfg(test)]
fn entry(c: &Connection, store: &str, id: String, title: String, receipt: Option<Receipt>) -> Result<Entry> {
    Ok(entries(c, store, [(id, title, receipt)])?.remove(0))
}

#[derive(Clone, Serialize)]
pub(crate) struct Progress {
    pub phase: String,
    pub current: Option<String>,
    pub items_done: usize,
    pub items_total: usize,
    pub file: Option<String>,
    pub bytes: u64,
    pub files_done: usize,
    pub files_total: usize,
    pub stopping: bool,
    #[serde(skip)]
    started: Instant,
    #[serde(skip)]
    activity: Instant,
    #[serde(skip)]
    published: Instant,
}
pub(crate) struct Run {
    generation: String,
    progress: Mutex<Progress>,
    activity: crate::activity::Handle,
}
// Only queued work is owned here. The running future owns its entry, so success, errors, and cancellation all
// remove it when the actual work has settled. Old futures cannot update or remove a newer batch's progress.
static QUEUED: LazyLock<Mutex<BTreeMap<String, Arc<Run>>>> = LazyLock::new(|| Mutex::new(BTreeMap::new()));
static LIVE: LazyLock<Mutex<BTreeMap<String, Weak<Run>>>> = LazyLock::new(|| Mutex::new(BTreeMap::new()));
tokio::task_local! { pub(crate) static STORE: Arc<Run>; }
fn make(store: &str, generation: &str, name: &str, total: usize) -> Arc<Run> {
    let now = Instant::now();
    let activity =
        crate::activity::start("store_import", format!("{name} · {}", crate::i18n::tr!("upload-queue")), None);
    activity.stop_at(Some(format!("/api/admin/stores/{store}/pause")));
    let run = Arc::new(Run {
        generation: generation.into(),
        activity,
        progress: Mutex::new(Progress {
            phase: "catalog".into(),
            current: None,
            items_done: 0,
            items_total: total,
            file: None,
            bytes: 0,
            files_done: 0,
            files_total: 0,
            stopping: false,
            started: now,
            activity: now,
            published: now,
        }),
    });
    LIVE.lock().unwrap_or_else(PoisonError::into_inner).insert(store.into(), Arc::downgrade(&run));
    run
}
pub(crate) fn queued(store: &str, generation: &str, name: &str, total: usize) {
    let run = make(store, generation, name, total);
    run.activity.queued(true);
    publish(&run, &run.progress.lock().unwrap_or_else(PoisonError::into_inner));
    QUEUED.lock().unwrap_or_else(PoisonError::into_inner).insert(store.into(), run);
}
pub(crate) fn begin(store: &str, generation: &str, name: &str, total: usize) -> Arc<Run> {
    let run = QUEUED
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .remove(store)
        .filter(|r| r.generation == generation)
        .unwrap_or_else(|| make(store, generation, name, total));
    run.activity.queued(false);
    publish(&run, &run.progress.lock().unwrap_or_else(PoisonError::into_inner));
    run
}
pub(crate) fn cancel(store: &str) {
    QUEUED.lock().unwrap_or_else(PoisonError::into_inner).remove(store);
    let run = LIVE.lock().unwrap_or_else(PoisonError::into_inner).get(store).and_then(Weak::upgrade);
    if let Some(run) = run {
        let mut p = run.progress.lock().unwrap_or_else(PoisonError::into_inner);
        p.stopping = true;
        run.activity.stop_at(None);
        publish(&run, &p);
    }
}
fn publish(run: &Run, p: &Progress) {
    use crate::i18n::tr;
    let phase = if p.stopping {
        tr!("maintenance-stopping")
    } else {
        match p.phase.as_str() {
            "catalog" | "manifest" => tr!("store-phase-catalog"),
            "inspect" | "checksum" => tr!("store-phase-inspect"),
            "extract" => tr!("store-phase-extract"),
            "handoff" => tr!("activity-queued"),
            _ => tr!("store-phase-download"),
        }
    };
    let mut detail = vec![tr!("store-import-items", done = p.items_done, total = p.items_total), phase];
    if let Some(item) = &p.current {
        detail.push(item.clone());
    }
    if let Some(file) = &p.file {
        detail.push(file.clone());
    }
    if p.bytes > 0 {
        detail.push(crate::maintenance::human_bytes(p.bytes));
    }
    if p.files_total > 0 {
        detail.push(tr!("upload-files-of", done = p.files_done, total = p.files_total));
    }
    run.activity.detail(detail.join(" · "));
    // Files describe the current item's download, not completed imports. Leave unknown phases indeterminate.
    run.activity.fraction(
        (!p.stopping && p.phase == "download" && p.files_total > 0)
            .then_some(p.files_done as f32 / p.files_total as f32),
    );
}
pub(crate) fn update(f: impl FnOnce(&mut Progress)) {
    let _ = STORE.try_with(|run| {
        let mut p = run.progress.lock().unwrap_or_else(PoisonError::into_inner);
        f(&mut p);
        p.activity = Instant::now();
        if p.published.elapsed() >= std::time::Duration::from_millis(250) {
            publish(run, &p);
            p.published = Instant::now();
        }
    });
}
pub(crate) fn flush() {
    let _ = STORE.try_with(|run| publish(run, &run.progress.lock().unwrap_or_else(PoisonError::into_inner)));
}
pub(crate) fn item(title: &str, index: usize) {
    update(|p| {
        p.current = Some(title.into());
        p.items_done = index;
        p.file = None;
        p.files_done = 0;
        p.files_total = 0;
        p.phase = "manifest".into();
    });
    flush();
}
pub(crate) fn item_done(done: usize) {
    update(|p| p.items_done = done);
    flush();
}
pub(crate) fn phase(phase: &str) {
    update(|p| p.phase = phase.into());
    flush();
}
pub(crate) fn bytes(n: usize) {
    update(|p| p.bytes += n as u64);
}
pub(crate) fn view(store: &str) -> serde_json::Value {
    let run = LIVE.lock().unwrap_or_else(PoisonError::into_inner).get(store).and_then(Weak::upgrade);
    let Some(run) = run else { return serde_json::Value::Null };
    let p = run.progress.lock().unwrap_or_else(PoisonError::into_inner);
    let mut value = serde_json::to_value(&*p).unwrap_or_default();
    value["elapsed"] = p.started.elapsed().as_secs().into();
    value["idle"] = p.activity.elapsed().as_secs().into();
    value
}

/// Called in the enqueue transaction, after download and validation have succeeded.
pub(crate) fn replacement(c: &Connection, old: Option<&str>) -> Result<Option<String>> {
    let Some(pack) = old else { return Ok(None) };
    if crate::db::get_pack(c, pack)?.is_none() {
        return Ok(None);
    }
    let busy: bool = c.query_row(
        "SELECT EXISTS(SELECT 1 FROM jobs WHERE pack_id=?1 AND status IN ('queued','running'))",
        [pack],
        |r| r.get(0),
    )?;
    ensure!(!busy, "the previous pack is still processing; try reimport after it finishes");
    Ok(Some(pack.to_owned()))
}

/// The exclusive ingest job clears the old contents in small writes. Clearing is restartable; after the flag is
/// removed, ordinary ingestion resumes without clearing files already processed by an interrupted attempt.
pub(crate) fn reset_pack(c: &mut Connection, pack: &str, job: i64) -> Result<()> {
    ensure!(crate::fab::is_import(c, pack)?, "replacement requires a store import marker");
    crate::db::empty_pack(c, pack, false)?;
    loop {
        let tx = crate::db::transaction(c, "stores::reset_unity_metadata")?;
        let n = tx.execute("DELETE FROM unity_guids WHERE pack_id=?1 AND guid IN (SELECT guid FROM unity_guids WHERE pack_id=?1 LIMIT 250)", [pack])?;
        tx.commit()?;
        if n < 250 {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let tx = crate::db::transaction(c, "stores::reset_pack")?;
    tx.execute("UPDATE packs SET archived_at=NULL, files_done=0, error=NULL WHERE id=?1", [pack])?;
    tx.execute("UPDATE jobs SET payload=json_set(payload,'$.store_replace',0) WHERE id=?1", [job])?;
    tx.commit()?;
    Ok(())
}

#[derive(Clone, Serialize, Deserialize)]
pub(crate) struct Outcome {
    pub id: String,
    pub title: String,
    pub state: String,
    #[serde(default)]
    pub problem: Option<String>,
}

/// Provider errors may contain paths or addresses. Never retain signed download URLs in status or activity.
pub(crate) fn problem(error: &anyhow::Error) -> String {
    static URL: LazyLock<regex::Regex> = LazyLock::new(|| regex::Regex::new(r"https?://[^\s]+").expect("URL pattern"));
    let message = crate::recent_log::scrub(&format!("{error:#}"));
    URL.replace_all(&message, "[store address]").chars().take(1500).collect()
}

/// Persist actionable store failures independently of the last batch's status. Success clears only that item.
pub(crate) async fn report(state: &crate::AppState, store: &str, id: &str, title: &str, problem: Option<&str>) {
    let subject = format!("{store} / {id}");
    let message = problem.map(|p| format!("{title}: {p}"));
    let result = crate::db::call(&state.pool, move |c| {
        if let Some(message) = message {
            crate::issues::record(
                c,
                crate::issues::STORE_IMPORT,
                crate::issues::At { subject: &subject, ..Default::default() },
                &message,
            )?;
        } else {
            c.execute(
                "DELETE FROM issues WHERE kind=?1 AND subject=?2 AND pack_id IS NULL AND location_id IS NULL",
                rusqlite::params![crate::issues::STORE_IMPORT, subject],
            )?;
        }
        Ok(())
    })
    .await;
    if let Err(error) = result {
        tracing::warn!(server_issue=true, error=%error, "couldn't record store import result");
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    fn activity_for(name: &str) -> Vec<crate::activity::Entry> {
        crate::activity::snapshot().into_iter().filter(|e| e.label.starts_with(name)).collect()
    }
    #[tokio::test]
    async fn queued_import_becomes_running_and_cancel_waits_for_cleanup() {
        let name = "lifecycle-test";
        queued(name, "one", name, 2);
        let entry = activity_for(name).remove(0);
        assert_eq!(entry.state, "queued");
        let run = begin(name, "one", name, 2);
        assert_eq!(activity_for(name)[0].id, entry.id);
        assert_eq!(activity_for(name)[0].state, "running");
        STORE
            .scope(Arc::clone(&run), async {
                item("First", 0);
                update(|p| {
                    p.phase = "download".into();
                    p.file = Some("first.uasset".into());
                    p.files_done = 1;
                    p.files_total = 2;
                });
                bytes(123);
                flush();
                assert_eq!(activity_for(name)[0].progress, Some(0.5));
                item("Second", 1);
                assert_eq!(view(name)["file"], serde_json::Value::Null);
                assert_eq!(view(name)["bytes"], 123);
                assert_eq!(view(name)["items_done"], 1);
                assert_eq!(activity_for(name)[0].progress, None);
            })
            .await;
        cancel(name);
        assert_eq!(view(name)["stopping"], true);
        assert!(activity_for(name)[0].stop.is_none());
        queued(name, "two", name, 3);
        STORE
            .scope(Arc::clone(&run), async {
                bytes(999);
            })
            .await;
        assert_eq!(view(name)["bytes"], 0, "old cleanup must not change the next batch");
        drop(run);
        assert_eq!(activity_for(name).len(), 1);
        cancel(name);
        assert!(activity_for(name).is_empty());
        assert!(view(name).is_null());
    }
    #[tokio::test]
    async fn failed_import_drops_activity_and_live_progress() {
        let name = "failed-activity-test";
        let result: Result<()> = STORE
            .scope(begin(name, "one", name, 1), async {
                phase("extract");
                anyhow::bail!("bad archive")
            })
            .await;
        assert!(result.is_err());
        assert!(activity_for(name).is_empty());
        assert!(view(name).is_null());
    }
    #[test]
    fn failure_details_keep_cause_but_remove_credentials() {
        let text = problem(&anyhow::anyhow!(
            "download failed https://example.test/file?signature=secret-value token=private-value"
        ));
        assert!(text.contains("download failed"));
        assert!(!text.contains("secret-value"));
        assert!(!text.contains("private-value"));
        assert!(!text.contains("example.test"));
        let old: Outcome = serde_json::from_value(json!({"id":"a","title":"A","state":"failed"})).unwrap();
        assert!(old.problem.is_none());
    }
    #[test]
    fn selection_requires_explicit_items_and_force_is_a_subset() {
        assert!(Selection::default().validate().is_err());
        assert!(Selection { items: vec!["a".into()], reimport: vec!["b".into()] }.validate().is_err());
        assert!(Selection { items: vec!["a".into(), "a".into()], reimport: vec![] }.validate().is_err());
        assert!(Selection { items: vec!["a".into()], reimport: vec!["a".into()] }.validate().is_ok());
    }
    #[test]
    fn history_survives_pack_deletion_and_is_separate_for_each_store() {
        let mut c = crate::db::test_library();
        c.execute("INSERT INTO packs(id,name,status,source,created_at) VALUES ('p','Pack','ready','test','x')", [])
            .unwrap();
        c.execute(
            "INSERT INTO settings(key,value) VALUES ('store_pack:p',?1)",
            [json!({"item":"itch:asset"}).to_string()],
        )
        .unwrap();
        assert!(entry(&c, "itch", "asset".into(), "Pack".into(), None).unwrap().pack.is_some());
        crate::db::delete_pack(&mut c, "p").unwrap();
        let e = entry(&c, "itch", "asset".into(), "Pack".into(), None).unwrap();
        assert!(e.imported);
        assert!(e.pack.is_none());
        assert!(!entry(&c, "blenderkit", "asset".into(), "Pack".into(), None).unwrap().imported);
    }
    #[test]
    fn replacement_resets_nested_assets_but_keeps_pack_identity_and_serializes_jobs() {
        let mut c = crate::db::test_library();
        c.execute("INSERT INTO packs(id,name,status,source,created_at) VALUES ('p','My name','ready','test','x')", [])
            .unwrap();
        c.execute("INSERT INTO settings(key,value) VALUES ('fab_pack:p','{}')", []).unwrap();
        c.execute("INSERT INTO blobs(hash,size,created_at) VALUES ('h',1,'x')", []).unwrap();
        for id in ["nested", "converted"] {
            c.execute("INSERT INTO assets(id,pack_id,blob_hash,path,name,ext,kind,meta,created_at,updated_at) VALUES (?1,'p','h',?1,?1,'png','texture','{}','x','x')", [id]).unwrap();
        }
        c.execute("INSERT INTO asset_origin(asset_id,path,ext,orig_hash,converter,method,converted_at) VALUES ('converted','nested.zip/T.uasset','uasset','original','test r1','native','x')", []).unwrap();
        assert_eq!(replacement(&c, Some("p")).unwrap().as_deref(), Some("p"));
        let job =
            crate::db::enqueue(&c, crate::jobs::INGEST, Some("p"), &json!({"from":"staging","store_replace":true}))
                .unwrap();
        assert!(replacement(&c, Some("p")).is_err());
        crate::db::enqueue(&c, crate::jobs::RETAG, Some("p"), &json!({})).unwrap();
        assert_eq!(crate::db::claim_job(&c, 1).unwrap().unwrap().id, job);
        assert!(crate::db::claim_job(&c, 1).unwrap().is_none());
        reset_pack(&mut c, "p", job).unwrap();
        assert_eq!(
            c.query_row("SELECT COUNT(*) FROM assets WHERE pack_id='p'", [], |r| r.get::<_, i64>(0)).unwrap(),
            0
        );
        assert_eq!(crate::db::get_pack(&c, "p").unwrap().unwrap().name, "My name");
        assert!(crate::db::claim_job(&c, 1).unwrap().is_none());
        crate::db::finish_job(&c, job, None, None).unwrap();
        assert!(crate::db::claim_job(&c, 1).unwrap().is_some());
    }
    #[tokio::test]
    async fn progress_is_scoped_to_its_store_and_does_not_write_to_sqlite() {
        let run = begin("progress-test", "one", "Test", 2);
        STORE
            .scope(Arc::clone(&run), async {
                phase("inspect");
                bytes(123);
            })
            .await;
        let p = view("progress-test");
        assert_eq!(p["bytes"], 123);
        assert_eq!(p["phase"], "inspect");
        assert!(view("not-started").is_null());
    }
}
