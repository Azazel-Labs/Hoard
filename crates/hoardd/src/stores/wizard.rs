//! Explicit import selections and transient, credential-free progress.
use anyhow::{Result, ensure};
use rusqlite::{Connection, OptionalExtension};
use serde::{Deserialize, Serialize};
use std::{
    collections::{BTreeMap, BTreeSet},
    sync::{LazyLock, Mutex, PoisonError},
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
    pub file: Option<String>,
    pub bytes: u64,
    pub files_done: usize,
    pub files_total: usize,
    #[serde(skip)]
    started: Instant,
    #[serde(skip)]
    activity: Instant,
}
static PROGRESS: LazyLock<Mutex<BTreeMap<String, Progress>>> = LazyLock::new(|| Mutex::new(BTreeMap::new()));
tokio::task_local! { pub(crate) static STORE: String; }
pub(crate) fn start(store: &str) {
    let now = Instant::now();
    PROGRESS.lock().unwrap_or_else(PoisonError::into_inner).insert(
        store.into(),
        Progress {
            phase: "catalog".into(),
            file: None,
            bytes: 0,
            files_done: 0,
            files_total: 0,
            started: now,
            activity: now,
        },
    );
}
pub(crate) fn update(f: impl FnOnce(&mut Progress)) {
    let _ = STORE.try_with(|store| {
        if let Some(p) = PROGRESS.lock().unwrap_or_else(PoisonError::into_inner).get_mut(store) {
            f(p);
            p.activity = Instant::now();
        }
    });
}
pub(crate) fn phase(phase: &str) {
    update(|p| p.phase = phase.into());
}
pub(crate) fn bytes(n: usize) {
    update(|p| p.bytes += n as u64);
}
pub(crate) fn view(store: &str) -> serde_json::Value {
    let all = PROGRESS.lock().unwrap_or_else(PoisonError::into_inner);
    let Some(p) = all.get(store) else { return serde_json::Value::Null };
    let mut value = serde_json::to_value(p).unwrap_or_default();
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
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
        start("progress-test");
        STORE
            .scope("progress-test".into(), async {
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
