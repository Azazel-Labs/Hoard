//! Server diagnostics use their own SQLite file: library writes must never prevent recording or dismissing errors.
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex, Once, PoisonError};
use std::time::Duration;

use anyhow::Result;
use rusqlite::{Connection, OpenFlags, params};

pub(crate) const KIND: &str = "server";
const SAVE_OPERATION: &str = "diagnostics::save";
const LIMIT: usize = 512;
static DATABASES: LazyLock<Mutex<BTreeMap<String, Arc<Database>>>> = LazyLock::new(Mutex::default);
static ACTIVE: Mutex<Option<String>> = Mutex::new(None);
static WORKER: Once = Once::new();

#[derive(Clone)]
pub(crate) struct Incident {
    pub(crate) key: String,
    pub(crate) operation: String,
    pub(crate) message: String,
    pub(crate) count: i64,
    first_at: String,
    pub(crate) last_at: String,
}

#[derive(Default)]
struct Database {
    pending: Mutex<BTreeMap<String, Incident>>,
    // Serializes saving, reading and dismissing; recording a log never waits for disk I/O.
    saving: Mutex<()>,
}

pub(crate) fn activate(c: &Connection) {
    // Use SQLite's resolved path, exactly as lock tracking and the Issues API do, even for a relative --data path.
    *ACTIVE.lock().unwrap_or_else(PoisonError::into_inner) = c.path().map(str::to_owned);
}

pub(crate) fn active() -> Option<String> {
    ACTIVE.lock().unwrap_or_else(PoisonError::into_inner).clone()
}

fn database(path: &str) -> Arc<Database> {
    Arc::clone(DATABASES.lock().unwrap_or_else(PoisonError::into_inner).entry(path.into()).or_default())
}

fn store_path(path: &str) -> PathBuf {
    Path::new(path).with_extension("diagnostics.db")
}

/// Called from the lock watchdog and busy handler: no SQLite or filesystem work here.
pub(crate) fn note(path: &str, operation: &str, message: &str) {
    record(path, operation, operation, message);
}

/// `key` identifies a log call site, so changing error text and request IDs do not flood the list.
pub(crate) fn record(path: &str, key: &str, title: &str, message: &str) {
    if path.is_empty() || path.starts_with("memory:") || path.ends_with(".diagnostics.db") {
        return;
    }
    let db = database(path);
    let now = super::now();
    let mut pending = db.pending.lock().unwrap_or_else(PoisonError::into_inner);
    let mut key = blake3::hash(key.as_bytes()).to_hex().to_string();
    if pending.len() >= LIMIT && !pending.contains_key(&key) {
        key = "overflow".into();
    }
    let entry = pending.entry(key.clone()).or_insert_with(|| Incident {
        key,
        operation: crate::recent_log::scrub(title).chars().take(256).collect(),
        message: String::new(),
        count: 0,
        first_at: now.clone(),
        last_at: now.clone(),
    });
    entry.count += 1;
    entry.message = crate::recent_log::scrub(message).chars().take(8192).collect();
    entry.last_at = now;
    drop(pending);
    WORKER.call_once(|| {
        std::thread::Builder::new().name("hoard-server-issues".into()).spawn(|| {
            let mut last_error = None;
            loop {
                std::thread::sleep(Duration::from_secs(1));
                let paths: Vec<_> = DATABASES.lock().unwrap_or_else(PoisonError::into_inner).keys().cloned().collect();
                for path in paths {
                    if let Err(error) = flush(&path)
                        && last_error.is_none_or(|at: std::time::Instant| at.elapsed() >= Duration::from_secs(60))
                    {
                        // A failure of the recorder cannot recursively become more work for the recorder.
                        tracing::warn!(issue_scope = "diagnostics", error = %error, "couldn't save server issues; keeping them queued");
                        last_error = Some(std::time::Instant::now());
                    }
                }
            }
        }).expect("start server issue recorder");
    });
}

fn open_store(path: &str) -> Result<Connection> {
    let mut c = Connection::open(store_path(path))?;
    c.busy_timeout(Duration::ZERO)?;
    c.execute_batch("PRAGMA journal_mode = WAL;")?;
    let tracking = super::locks::install(&mut c)?;
    c.wal_hook(Some(move |_: &mut rusqlite::hooks::Wal, _| {
        tracking.finish();
        Ok(())
    }))?;
    let tx = super::transaction(&c, "diagnostics::initialize")?;
    tx.execute_batch(
        "CREATE TABLE IF NOT EXISTS incidents (
        key TEXT PRIMARY KEY, title TEXT NOT NULL, message TEXT NOT NULL, count INTEGER NOT NULL,
        first_at TEXT NOT NULL, last_at TEXT NOT NULL
    );",
    )?;
    tx.commit()?;
    Ok(c)
}

/// Merge durable diagnostics with logs still queued for the recorder, independently of the library database.
pub(crate) fn read(path: &str) -> Result<Vec<Incident>> {
    let db = database(path);
    let _saving = db.saving.lock().unwrap_or_else(PoisonError::into_inner);
    read_locked(path, &db)
}

fn read_locked(path: &str, db: &Database) -> Result<Vec<Incident>> {
    let mut rows = BTreeMap::new();
    let file = store_path(path);
    if file.exists() {
        let c = Connection::open_with_flags(file, OpenFlags::SQLITE_OPEN_READ_ONLY)?;
        c.busy_timeout(Duration::from_millis(100))?;
        let mut stmt = c.prepare("SELECT key, title, message, count, first_at, last_at FROM incidents")?;
        for row in stmt.query_map([], |r| {
            Ok(Incident {
                key: r.get(0)?,
                operation: r.get(1)?,
                message: r.get(2)?,
                count: r.get(3)?,
                first_at: r.get(4)?,
                last_at: r.get(5)?,
            })
        })? {
            let row = row?;
            rows.insert(row.key.clone(), row);
        }
    }
    for pending in db.pending.lock().unwrap_or_else(PoisonError::into_inner).values() {
        let mut incident = pending.clone();
        if let Some(saved) = rows.get(&incident.key) {
            incident.count += saved.count;
            incident.first_at.clone_from(&saved.first_at);
        }
        rows.insert(incident.key.clone(), incident);
    }
    let mut rows: Vec<_> = rows.into_values().collect();
    rows.sort_by(|a, b| b.last_at.cmp(&a.last_at));
    Ok(rows)
}

fn acknowledge(db: &Database, batch: &[Incident]) {
    let mut pending = db.pending.lock().unwrap_or_else(PoisonError::into_inner);
    for saved in batch {
        if let Some(entry) = pending.get_mut(&saved.key) {
            entry.count -= saved.count;
            if entry.count == 0 {
                pending.remove(&saved.key);
            }
        }
    }
}

/// Persist without acquiring any lock on the primary library database.
fn flush(path: &str) -> Result<()> {
    let db = database(path);
    let _saving = db.saving.lock().unwrap_or_else(PoisonError::into_inner);
    let batch: Vec<_> = db.pending.lock().unwrap_or_else(PoisonError::into_inner).values().cloned().collect();
    if batch.is_empty() {
        return Ok(());
    }
    let c = open_store(path)?;
    let tx = super::transaction(&c, SAVE_OPERATION)?;
    for incident in &batch {
        tx.prepare_cached(
            "INSERT INTO incidents (key, title, message, count, first_at, last_at)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT (key) DO UPDATE SET title = excluded.title, message = excluded.message,
                 count = incidents.count + excluded.count, last_at = excluded.last_at",
        )?
        .execute(params![
            incident.key,
            incident.operation,
            incident.message,
            incident.count,
            incident.first_at,
            incident.last_at
        ])?;
    }
    tx.execute(
        "DELETE FROM incidents WHERE key IN (SELECT key FROM incidents ORDER BY last_at DESC, key LIMIT -1 OFFSET ?1)",
        [LIMIT as i64],
    )?;
    tx.commit()?;
    acknowledge(&db, &batch);
    Ok(())
}

/// Dismiss queued and saved entries together; logs arriving during dismissal remain as new occurrences.
pub(crate) fn dismiss(path: &str, keys: &[String]) -> Result<usize> {
    let db = database(path);
    let _saving = db.saving.lock().unwrap_or_else(PoisonError::into_inner);
    let found = read_locked(path, &db)?.into_iter().filter(|i| keys.contains(&i.key)).count();
    let batch: Vec<_> = db
        .pending
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .values()
        .filter(|i| keys.contains(&i.key))
        .cloned()
        .collect();
    let c = open_store(path)?;
    let tx = super::transaction(&c, "diagnostics::dismiss")?;
    for key in keys {
        tx.prepare_cached("DELETE FROM incidents WHERE key = ?1")?.execute([key])?;
    }
    tx.commit()?;
    acknowledge(&db, &batch);
    Ok(found)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn diagnostics_save_and_dismiss_while_the_primary_writer_is_locked() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("hoard.db");
        let pool = crate::db::open(&path, dir.path()).unwrap();
        let c = pool.get().unwrap();
        let tx = crate::db::transaction(&c, "retag::test").unwrap();
        let path = c.path().unwrap();
        note(path, "retag::test", "job=103 held=5s token=secret");
        note(path, "retag::test", "job=104 held=6s token=private");
        flush(path).unwrap();
        flush(path).unwrap();
        assert!(!c.is_autocommit());
        let rows = read(path).unwrap();
        assert_eq!(rows.len(), 1);
        assert_eq!(rows[0].count, 2);
        assert!(!rows[0].message.contains("private"));
        let reopened = Connection::open(store_path(path)).unwrap();
        assert_eq!(reopened.query_row("SELECT count FROM incidents", [], |r| r.get::<_, i64>(0)).unwrap(), 2);
        assert_eq!(c.query_row("SELECT count(*) FROM issues", [], |r| r.get::<_, i64>(0)).unwrap(), 0);
        assert_eq!(dismiss(path, &[rows[0].key.clone()]).unwrap(), 1);
        assert!(read(path).unwrap().is_empty());
        assert!(!c.is_autocommit());
        tx.commit().unwrap();
    }
}
