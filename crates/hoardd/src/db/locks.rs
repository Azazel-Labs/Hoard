//! Named write owners and a watchdog that reports a long hold before it finishes.
use std::collections::HashMap;
use std::ops::Deref;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex, PoisonError, Weak};
use std::time::{Duration, Instant};

use rusqlite::{Connection, Transaction, TransactionBehavior, functions::FunctionFlags};

pub(super) const LIMIT: Duration = Duration::from_secs(5);
static NEXT: AtomicU64 = AtomicU64::new(1);
static CONNECTIONS: LazyLock<Mutex<HashMap<u64, Weak<Tracked>>>> = LazyLock::new(Mutex::default);
static WATCHDOG: std::sync::Once = std::sync::Once::new();

#[derive(Clone, Debug)]
struct Owner {
    operation: String,
    context: String,
    span: tracing::Span,
    dispatch: tracing::Dispatch,
    since: Instant,
    reported: bool,
    explicit: bool,
}

#[derive(Debug)]
struct Attempt {
    owner: Owner,
    waiting: bool,
}

#[derive(Debug)]
pub(super) struct Tracked {
    id: u64,
    database: String,
    owner: Mutex<Option<Owner>>,
    statement: Mutex<Option<Attempt>>,
}

impl Tracked {
    pub(super) fn begin(&self, operation: impl Into<String>) {
        let mut owner = self.owner.lock().unwrap_or_else(PoisonError::into_inner);
        if owner.is_none() {
            *owner = Some(Owner {
                operation: operation.into(),
                context: crate::recent_log::current_context(),
                span: tracing::Span::current(),
                dispatch: tracing::dispatcher::get_default(Clone::clone),
                since: Instant::now(),
                reported: false,
                explicit: true,
            });
        }
    }

    pub(super) fn changed(&self) {
        // A short statement may resume and write before the next VM progress callback.
        self.progressing();
        let attempt = self.statement.lock().unwrap_or_else(PoisonError::into_inner);
        let mut owner = self.owner.lock().unwrap_or_else(PoisonError::into_inner);
        if owner.is_none() {
            *owner = Some(attempt.as_ref().map_or_else(|| Owner::capture("SQLite write", false), |a| a.owner.clone()));
        }
    }

    pub(super) fn blocked(&self) {
        if let Some(a) = self.statement.lock().unwrap_or_else(PoisonError::into_inner).as_mut() {
            a.waiting = true;
        }
    }

    fn progressing(&self) {
        if let Some(a) = self.statement.lock().unwrap_or_else(PoisonError::into_inner).as_mut()
            && a.waiting
        {
            a.waiting = false;
            a.owner.since = Instant::now();
        }
    }

    fn snapshot(&self) -> Option<Owner> {
        let owner = self.owner.lock().unwrap_or_else(PoisonError::into_inner).clone();
        owner.or_else(|| {
            self.statement
                .lock()
                .unwrap_or_else(PoisonError::into_inner)
                .as_ref()
                .filter(|a| !a.waiting)
                .map(|a| a.owner.clone())
        })
    }

    pub(super) fn finish(&self) {
        self.finish_after(None);
    }

    /// Ends the write, `commit` having taken this long of it, if it was committed.
    fn finish_after(&self, commit: Option<Duration>) {
        let owner = self.owner.lock().unwrap_or_else(PoisonError::into_inner).take();
        let statement = self.statement.lock().unwrap_or_else(PoisonError::into_inner).take();
        // A completed implicit write must not reappear as an active statement during post-commit work.
        if let Some(owner) = owner.or_else(|| statement.filter(|a| !a.waiting).map(|a| a.owner)) {
            if owner.reported {
                self.ended(&owner, commit);
            } else {
                self.report(&owner);
            }
        }
    }

    /// A write the watchdog reported as it passed the limit has ended: how long it was held in all, which the report
    /// can't say, and how much of that the commit took (it may checkpoint the write-ahead log too).
    fn ended(&self, owner: &Owner, commit: Option<Duration>) {
        tracing::dispatcher::with_default(&owner.dispatch, || {
            tracing::warn!(parent: &owner.span, database = %self.database, holder_connection = self.id,
                holder_operation = %owner.operation, held_secs = owner.since.elapsed().as_secs_f64(),
                commit_secs = commit.map(|c| c.as_secs_f64()), "database write that exceeded its time budget ended");
        });
    }

    fn report(&self, owner: &Owner) {
        if !owner.reported && owner.since.elapsed() >= LIMIT {
            super::incidents::note(
                &self.database,
                &owner.operation,
                &format!(
                    "Database write held for {:.3}s (limit {}s). Operation: {}. Context: {}. Connection: {}.",
                    owner.since.elapsed().as_secs_f64(),
                    LIMIT.as_secs(),
                    owner.operation,
                    owner.context,
                    self.id,
                ),
            );
            tracing::dispatcher::with_default(&owner.dispatch, || {
                tracing::error!(parent: &owner.span, database = %self.database, holder_connection = self.id,
                holder_operation = %owner.operation, holder_context = %owner.context, explicit_transaction = owner.explicit,
                held_secs = owner.since.elapsed().as_secs_f64(), limit_secs = LIMIT.as_secs(),
                "database write exceeded its time budget; move preparation outside the transaction or use shorter batches");
            });
        }
    }

    fn check(&self) {
        let report = {
            let mut owner = self.owner.lock().unwrap_or_else(PoisonError::into_inner);
            owner.as_mut().filter(|o| !o.reported && o.since.elapsed() >= LIMIT).map(|o| {
                let report = o.clone();
                o.reported = true;
                report
            })
        };
        if let Some(owner) = report {
            self.report(&owner);
        } else if self.owner.lock().unwrap_or_else(PoisonError::into_inner).is_none() {
            let report = {
                let mut attempt = self.statement.lock().unwrap_or_else(PoisonError::into_inner);
                attempt.as_mut().filter(|a| !a.waiting && !a.owner.reported && a.owner.since.elapsed() >= LIMIT).map(
                    |a| {
                        let report = a.owner.clone();
                        a.owner.reported = true;
                        report
                    },
                )
            };
            if let Some(owner) = report {
                self.report(&owner);
            }
        }
    }

    pub(super) fn waiting(&self, waited: Duration, gave_up: bool) {
        let owners: Vec<_> = connections()
            .into_iter()
            .filter(|c| c.database == self.database && c.id != self.id)
            .filter_map(|c| {
                let owner = c.snapshot();
                owner.map(|o| (c.id, o))
            })
            .collect();
        if gave_up {
            let holder = owners
                .iter()
                .map(|(id, owner)| {
                    format!(
                        "{} [{}], connection {}, held {:.3}s",
                        owner.operation,
                        owner.context,
                        id,
                        owner.since.elapsed().as_secs_f64(),
                    )
                })
                .collect::<Vec<_>>()
                .join("; ");
            let holder = if holder.is_empty() { "external process or untracked connection" } else { &holder };
            super::incidents::note(
                &self.database,
                "Database write timed out",
                &format!(
                    "Write gave up after {:.3}s. Waiting context: {}. Waiting connection: {}. Holder: {holder}.",
                    waited.as_secs_f64(),
                    crate::recent_log::current_context(),
                    self.id,
                ),
            );
        }
        if owners.is_empty() {
            tracing::error!(database = %self.database, waiting_connection = self.id, waited_secs = waited.as_secs_f64(), gave_up,
                holder_context = "external process or untracked connection", "database write blocked; no Hoard owner recorded");
        }
        for (id, owner) in owners {
            tracing::error!(database = %self.database, waiting_connection = self.id, waited_secs = waited.as_secs_f64(), gave_up,
                holder_connection = id, holder_operation = %owner.operation, holder_context = %owner.context, explicit_transaction = owner.explicit,
                held_secs = owner.since.elapsed().as_secs_f64(), "database write blocked by named owner");
        }
    }
}

impl Owner {
    fn capture(operation: &str, explicit: bool) -> Self {
        Self {
            operation: operation.to_owned(),
            context: crate::recent_log::current_context(),
            span: tracing::Span::current(),
            dispatch: tracing::dispatcher::get_default(Clone::clone),
            since: Instant::now(),
            reported: false,
            explicit,
        }
    }
}

fn write_verb(sql: &str) -> Option<String> {
    // Never retain SQL, bindings, literals, or credentials in diagnostics.
    let verb = sql.split_whitespace().next()?.to_ascii_uppercase();
    (matches!(verb.as_str(), "INSERT" | "UPDATE" | "DELETE" | "REPLACE" | "CREATE" | "ALTER" | "DROP" | "VACUUM")
        && !temporary(sql))
    .then_some(verb)
}

/// Whether a statement changes only the connection's own temporary tables, as a search's rankings: those take no lock
/// on the database, so one that runs long holds up no one. A search filling them for over five seconds was reported as
/// a write held that long. Hoard names them `temp.` or makes them `CREATE TEMP`.
fn temporary(sql: &str) -> bool {
    let words: Vec<String> = sql.split_whitespace().take(8).map(str::to_ascii_uppercase).collect();
    let Some(first) = words.first() else { return false };
    if first == "CREATE" {
        return words.get(1).is_some_and(|w| w == "TEMP" || w == "TEMPORARY");
    }
    // The table changed is the word after INTO, FROM or TABLE, or after UPDATE (and OR ..., IF EXISTS).
    let skip =
        ["OR", "ROLLBACK", "ABORT", "REPLACE", "FAIL", "IGNORE", "IF", "EXISTS", "TABLE", "INDEX", "INTO", "FROM"];
    words.iter().skip(1).find(|w| !skip.contains(&w.as_str())).is_some_and(|w| w.starts_with("TEMP."))
}

fn connections() -> Vec<Arc<Tracked>> {
    let mut connections = CONNECTIONS.lock().unwrap_or_else(PoisonError::into_inner);
    connections.retain(|_, c| c.strong_count() > 0);
    connections.values().filter_map(Weak::upgrade).collect()
}

pub(super) fn install(c: &mut Connection) -> rusqlite::Result<Arc<Tracked>> {
    let id = NEXT.fetch_add(1, Ordering::Relaxed);
    let database = c.path().filter(|p| !p.is_empty()).map_or_else(|| format!("memory:{id}"), str::to_owned);
    let tracked = Arc::new(Tracked { id, database, owner: Mutex::new(None), statement: Mutex::new(None) });
    {
        // Connections come and go (the pool replaces its own every half hour, the issue recorder opens one for each
        // save): their entries go with the next one, not only when someone asks who holds a lock.
        let mut connections = CONNECTIONS.lock().unwrap_or_else(PoisonError::into_inner);
        connections.retain(|_, c| c.strong_count() > 0);
        connections.insert(id, Arc::downgrade(&tracked));
    }
    let registered = Arc::clone(&tracked);
    c.create_scalar_function(
        "hoard_connection_id",
        0,
        FunctionFlags::SQLITE_UTF8 | FunctionFlags::SQLITE_DIRECTONLY,
        move |_| Ok(registered.id as i64),
    )?;
    let statement = Arc::clone(&tracked);
    c.trace_v2(
        rusqlite::trace::TraceEventCodes::SQLITE_TRACE_STMT | rusqlite::trace::TraceEventCodes::SQLITE_TRACE_PROFILE,
        Some(move |event: rusqlite::trace::TraceEvent<'_>| {
            match event {
                rusqlite::trace::TraceEvent::Stmt(_, sql) => {
                    if let Some(verb) = write_verb(sql)
                        && !statement
                            .owner
                            .lock()
                            .unwrap_or_else(PoisonError::into_inner)
                            .as_ref()
                            .is_some_and(|o| o.explicit)
                    {
                        *statement.statement.lock().unwrap_or_else(PoisonError::into_inner) =
                            Some(Attempt { owner: Owner::capture(&format!("SQLite {verb}"), false), waiting: false });
                    }
                }
                rusqlite::trace::TraceEvent::Profile(sql, _) if write_verb(&sql.sql()).is_some() => {
                    statement.statement.lock().unwrap_or_else(PoisonError::into_inner).take();
                    // Explicit transactions remain owners between statements, including those changing no rows.
                    let implicit = statement
                        .owner
                        .lock()
                        .unwrap_or_else(PoisonError::into_inner)
                        .as_ref()
                        .is_some_and(|o| !o.explicit);
                    if implicit {
                        statement.finish();
                    }
                }
                _ => {}
            }
        }),
    )?;
    let progress = Arc::clone(&tracked);
    c.progress_handler(
        1000,
        Some(move || {
            progress.progressing();
            false
        }),
    )?;
    WATCHDOG.call_once(|| {
        std::thread::Builder::new()
            .name("hoard-db-lock-watchdog".into())
            .spawn(|| {
                loop {
                    std::thread::sleep(Duration::from_millis(100));
                    for connection in connections() {
                        connection.check();
                    }
                }
            })
            .expect("start database lock watchdog");
    });
    Ok(tracked)
}

pub(super) fn ensure_installed(c: &mut Connection) -> rusqlite::Result<()> {
    let installed: bool =
        c.query_row("SELECT EXISTS(SELECT 1 FROM pragma_function_list WHERE name = 'hoard_connection_id')", [], |r| {
            r.get(0)
        })?;
    if !installed {
        install(c)?;
    }
    Ok(())
}

pub(super) fn blocked_by(c: &Connection) -> String {
    let Ok(waiter) = tracked(c) else { return "database is locked by an untracked connection".into() };
    let owners: Vec<String> = connections()
        .into_iter()
        .filter(|c| c.database == waiter.database && c.id != waiter.id)
        .filter_map(|c| {
            c.snapshot().map(|o| {
                format!("{} [{}], connection {}, {:.3}s", o.operation, o.context, c.id, o.since.elapsed().as_secs_f64())
            })
        })
        .collect();
    if owners.is_empty() {
        "database is locked; holder is an external process or untracked connection".into()
    } else {
        format!("database is locked by {}", owners.join("; "))
    }
}

fn tracked(c: &Connection) -> rusqlite::Result<Arc<Tracked>> {
    let id = c.query_row("SELECT hoard_connection_id()", [], |r| r.get::<_, i64>(0))? as u64;
    CONNECTIONS
        .lock()
        .unwrap_or_else(PoisonError::into_inner)
        .get(&id)
        .and_then(Weak::upgrade)
        .ok_or(rusqlite::Error::InvalidQuery)
}

/// A named transaction: ownership starts immediately after BEGIN succeeds, even before any row changes.
#[derive(Debug)]
pub(crate) struct Write<'c> {
    tx: Option<Transaction<'c>>,
    tracked: Arc<Tracked>,
}
impl<'c> Deref for Write<'c> {
    type Target = Transaction<'c>;
    fn deref(&self) -> &Self::Target {
        self.tx.as_ref().expect("transaction still owned")
    }
}
impl Write<'_> {
    #[cfg(test)]
    pub(crate) fn rollback(mut self) -> rusqlite::Result<()> {
        let result = self.tx.take().expect("transaction still owned").rollback();
        self.tracked.finish();
        result
    }

    pub(crate) fn commit(mut self) -> rusqlite::Result<()> {
        let at = Instant::now();
        let result = self.tx.take().expect("transaction still owned").commit();
        self.tracked.finish_after(Some(at.elapsed()));
        result
    }
}
impl Drop for Write<'_> {
    fn drop(&mut self) {
        // Roll back and release SQLite first; a waiter must never see an unlocked owner while it still holds SQLite.
        drop(self.tx.take());
        self.tracked.finish();
    }
}

pub(crate) fn transaction<'c>(c: &'c Connection, operation: &'static str) -> rusqlite::Result<Write<'c>> {
    if operation.is_empty() {
        return Err(rusqlite::Error::InvalidParameterName("write operation must be named".into()));
    }
    let tracked = tracked(c)?;
    let tx = Transaction::new_unchecked(c, TransactionBehavior::Immediate).map_err(|error| {
        if let rusqlite::Error::SqliteFailure(code, _) = &error
            && code.code == rusqlite::ErrorCode::DatabaseBusy
        {
            return rusqlite::Error::SqliteFailure(*code, Some(blocked_by(c)));
        }
        error
    })?;
    tracked.begin(operation);
    Ok(Write { tx: Some(tx), tracked })
}

#[cfg(test)]
mod tests {
    use super::*;
    use tracing_subscriber::prelude::*;

    fn library() -> (tempfile::TempDir, super::super::Pool) {
        let dir = tempfile::tempdir().unwrap();
        let pool = super::super::open(&dir.path().join("hoard.db"), &dir.path().join("backups")).unwrap();
        (dir, pool)
    }

    #[test]
    fn ownership_begins_before_rows_change_and_read_only_rollbacks_do_not_erase_it() {
        let (_dir, pool) = library();
        let writer = pool.get().unwrap();
        let reader = pool.get().unwrap();
        let tx = transaction(&writer, "retag::prepare_test").unwrap();
        assert_eq!(tracked(&writer).unwrap().snapshot().unwrap().operation, "retag::prepare_test");
        reader.execute_batch("BEGIN DEFERRED; SELECT count(*) FROM settings; ROLLBACK;").unwrap();
        assert!(blocked_by(&reader).contains("retag::prepare_test"));
        reader.busy_timeout(Duration::ZERO).unwrap();
        let error = transaction(&reader, "waiting request").unwrap_err();
        assert_eq!(error.sqlite_error_code(), Some(rusqlite::ErrorCode::DatabaseBusy));
        assert!(error.to_string().contains("retag::prepare_test"));
        tx.commit().unwrap(); // No row changed: SQLite's WAL hook does not run.
        assert!(tracked(&writer).unwrap().snapshot().is_none());
        let tx = transaction(&writer, "retag::rolled_back").unwrap();
        drop(tx);
        assert!(tracked(&writer).unwrap().snapshot().is_none());
        assert!(transaction(&writer, "").is_err());
    }

    #[test]
    fn owners_of_other_databases_never_appear_in_a_lock_error() {
        let (_a, a) = library();
        let (_b, b) = library();
        let ca = a.get().unwrap();
        let cb = b.get().unwrap();
        let waiter = a.get().unwrap();
        let ta = transaction(&ca, "first database job").unwrap();
        let tb = transaction(&cb, "second database job").unwrap();
        let message = blocked_by(&waiter);
        assert!(message.contains("first database job"));
        assert!(!message.contains("second database job"));
        tb.commit().unwrap();
        assert!(blocked_by(&waiter).contains("first database job"));
        ta.commit().unwrap();
        assert!(blocked_by(&waiter).contains("external process or untracked connection"));
    }

    #[test]
    fn watchdog_reports_an_idle_owner_with_its_job_context_before_release() {
        #[derive(Clone)]
        struct Capture(std::sync::mpsc::Sender<String>);
        impl<S: tracing::Subscriber> tracing_subscriber::Layer<S> for Capture {
            fn on_event(&self, event: &tracing::Event<'_>, _: tracing_subscriber::layer::Context<'_, S>) {
                #[derive(Default)]
                struct Fields(String);
                impl tracing::field::Visit for Fields {
                    fn record_debug(&mut self, field: &tracing::field::Field, value: &dyn std::fmt::Debug) {
                        use std::fmt::Write as _;
                        write!(self.0, " {}={value:?}", field.name()).unwrap();
                    }
                }
                let level = *event.metadata().level();
                if level > tracing::Level::WARN {
                    return;
                }
                let mut fields = Fields(level.to_string());
                event.record(&mut fields);
                self.0.send(fields.0).ok();
            }
        }
        let (send, receive) = std::sync::mpsc::channel();
        let subscriber = tracing_subscriber::registry().with(crate::recent_log::layer()).with(Capture(send));
        tracing::subscriber::with_default(subscriber, || {
            let (_dir, pool) = library();
            let c = pool.get().unwrap();
            let span = tracing::info_span!("job", id = 103, kind = "retag", pack = "fixture-pack");
            let _entered = span.enter();
            let tx = transaction(&c, "retag::idle_test").unwrap();
            let tracked = tracked(&c).unwrap();
            // Age the live owner; the real watchdog must notice it without a waiter or another SQL statement.
            tracked.owner.lock().unwrap().as_mut().unwrap().since = Instant::now().checked_sub(LIMIT).unwrap();
            let line = receive.recv_timeout(Duration::from_secs(2)).unwrap();
            assert!(line.contains("retag::idle_test"), "{line}");
            assert!(line.contains("103") && line.contains("retag") && line.contains("fixture-pack"), "{line}");
            assert!(!c.is_autocommit());
            let incidents = super::super::incidents::read(c.path().unwrap()).unwrap();
            assert!(incidents.iter().any(|i| i.operation == "retag::idle_test" && i.message.contains("103")));
            assert!(tracked.owner.lock().unwrap().as_ref().unwrap().reported);
            tx.commit().unwrap();
            assert!(tracked.snapshot().is_none());
            // Once it ends, how long it was held in all and how long the commit took.
            let ended = receive.recv_timeout(Duration::from_secs(2)).unwrap();
            assert!(
                ended.starts_with("WARN") && ended.contains("ended") && ended.contains("retag::idle_test"),
                "{ended}"
            );
            let held: f64 = ended.split(" held_secs=").nth(1).unwrap().split(' ').next().unwrap().parse().unwrap();
            assert!(held >= LIMIT.as_secs_f64(), "{ended}");
            assert!(ended.contains(" commit_secs="), "{ended}");
        });
    }

    #[test]
    fn expensive_matching_refuses_to_run_while_a_write_is_held() {
        let c = crate::db::test_library();
        let tx = transaction(&c, "test::matching_guard").unwrap();
        assert!(
            crate::links::link_pack(&tx, "p", &HashMap::new())
                .unwrap_err()
                .to_string()
                .contains("outside a write transaction")
        );
        assert!(
            crate::animations::sort_pack(&tx, "p").unwrap_err().to_string().contains("outside a write transaction")
        );
        assert!(
            crate::links::assign_families(&tx, "p").unwrap_err().to_string().contains("outside a write transaction")
        );
    }

    #[test]
    fn waiting_is_not_charged_to_a_short_implicit_write() {
        let (_dir, pool) = library();
        let c = pool.get().unwrap();
        let tracked = tracked(&c).unwrap();
        let mut owner = Owner::capture("SQLite UPDATE", false);
        owner.since = Instant::now().checked_sub(LIMIT).unwrap();
        *tracked.statement.lock().unwrap() = Some(Attempt { owner, waiting: true });
        assert!(tracked.snapshot().is_none()); // A waiter is not a holder.
        let resumed = Instant::now();
        tracked.changed(); // A small UPDATE can reach its row hook without a VM progress callback.
        assert!(tracked.snapshot().unwrap().since >= resumed);
        tracked.finish(); // Post-commit work must not resurrect the statement as a holder.
        assert!(tracked.snapshot().is_none());
    }

    #[test]
    fn implicit_writes_do_not_leak_sql_values_or_leave_stale_owners() {
        let (_dir, pool) = library();
        let c = pool.get().unwrap();
        c.execute("INSERT INTO settings(key,value) VALUES ('secret-test', 'private-credential')", []).unwrap();
        assert!(tracked(&c).unwrap().snapshot().is_none());
        assert_eq!(write_verb("UPDATE settings SET value='private-credential'"), Some("UPDATE".into()));
    }

    /// A search's own temporary tables take no lock on the database: filling them isn't a write anyone waits for.
    #[test]
    fn statements_on_temporary_tables_hold_no_write() {
        for sql in [
            "INSERT INTO temp.word_rank (asset_id, rank) SELECT 1, 2",
            "INSERT OR IGNORE INTO temp.blend (id) VALUES (?1)",
            "INSERT OR REPLACE INTO temp.look_rank (hash, score) VALUES (?1, ?2)",
            "DELETE FROM temp.sorting",
            "CREATE TEMP TABLE IF NOT EXISTS sorting (row INTEGER PRIMARY KEY)",
            "create temporary table x (a)",
            "DROP TABLE IF EXISTS temp.redo",
            "UPDATE temp.named SET file = 1",
        ] {
            assert_eq!(write_verb(sql), None, "{sql}");
        }
        for (sql, verb) in [
            ("INSERT INTO assets (id) VALUES (1)", "INSERT"),
            ("INSERT OR IGNORE INTO asset_tags (asset_id) VALUES (1)", "INSERT"),
            ("DELETE FROM jobs WHERE id = 1", "DELETE"),
            ("CREATE INDEX assets_errored ON assets(pack_id)", "CREATE"),
            ("DROP TABLE IF EXISTS old_things", "DROP"),
            ("INSERT INTO main.temporary_things (a) VALUES (1)", "INSERT"),
        ] {
            assert_eq!(write_verb(sql).as_deref(), Some(verb), "{sql}");
        }
    }
}
