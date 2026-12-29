//! SQLite (WAL) metadata store with FTS5 search.
//!
//! The database only holds metadata. File bytes live in the blob store, so the DB stays small and
//! can be snapshotted with `VACUUM INTO` at any time (see the backup endpoint). It looks after itself (see `upkeep`).
//!
//! The schema and its upgrades are in `schema`; the queries are in a module per table they mostly read.

use std::cell::Cell;
use std::path::Path;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use r2d2_sqlite::SqliteConnectionManager;
use rusqlite::{Connection, InterruptHandle, TransactionBehavior};

mod assets;
mod changes;
mod collections;
mod edits;
pub(crate) mod incidents;
mod jobs;
mod kept;
mod locks;
pub(crate) use locks::{Write, transaction};
mod packs;
mod schema;
mod search;
#[cfg(test)]
mod stress;
mod tags;
mod units;
mod upkeep;

pub(crate) use assets::*;
pub(crate) use changes::library_writes;
pub(crate) use collections::*;
pub(crate) use edits::*;
pub(crate) use jobs::*;
pub(crate) use kept::{Kept, save_in as keep_in, save_later, saved_later};
pub(crate) use packs::*;
use schema::{MIGRATIONS, migrate};
pub(crate) use search::*;
pub(crate) use tags::*;
pub(crate) use units::*;
pub(crate) use upkeep::{empty_log, tidy};

pub(crate) type Pool = r2d2::Pool<SqliteConnectionManager>;
pub(crate) type Conn = r2d2::PooledConnection<SqliteConnectionManager>;

pub(crate) fn now() -> String {
    time::OffsetDateTime::now_utc().format(&time::format_description::well_known::Rfc3339).unwrap_or_default()
}

/// Open the database, upgrading its schema first if this build is newer (backing it up into `backups` before
/// touching it). Refuses a database written by a newer build rather than guess at a schema it doesn't know.
pub(crate) fn open(path: &Path, backups: &Path) -> Result<Pool> {
    // WAL is a property of the file, so set it once here, alone: on a new database the pool's connections would all
    // try to switch it at the same moment, and SQLite fails that race with "database is locked" (busy_timeout
    // doesn't cover it). After this, each connection's `journal_mode = WAL` below finds it set and is a no-op.
    Connection::open(path)
        .and_then(|c| c.execute_batch("PRAGMA journal_mode = WAL;"))
        .with_context(|| format!("open {}", path.display()))?;
    // Upgraded (and rewritten if need be) on a connection of its own first: the pool's each note what's changed with triggers on the tables
    // there are as they open (see `changes::watch`), and r2d2 opens them all at once.
    {
        let mut conn = Connection::open(path).with_context(|| format!("open {}", path.display()))?;
        set_up(&mut conn)?;
        migrate(&mut conn, backups, MIGRATIONS)?;
        // (It sets `temp_store`, which would throw away a pool connection's triggers.)
        upkeep::give_back_room_over_time(&conn);
    }
    // Writes finished on this database (by any of its connections), for a write that steps aside to tell when another
    // has had its turn (see `finished`).
    let written = Arc::new(AtomicU64::new(0));
    let manager = SqliteConnectionManager::file(path).with_init(move |c| {
        // First: setting `temp_store` throws away temporary triggers.
        let tracking = set_up(c)?;
        // What each transaction changes, for what's kept from the library to be put right (see `changes`).
        let pending = Arc::new(Mutex::new(changes::Pending::with_owner(Arc::clone(&tracking))));
        // (Its lock is only ever free: a connection is used by one thread at a time.)
        changes::watch(c, &pending)?;
        let (rolled, committed) = (Arc::clone(&pending), pending);
        let (undone, done) = (Arc::clone(&written), Arc::clone(&written));
        let database: Arc<str> = c.path().unwrap_or_default().into();
        let rollback_tracking = Arc::clone(&tracking);
        c.rollback_hook(Some(move || {
            changes::rolled_back(&mut rolled.lock().unwrap_or_else(std::sync::PoisonError::into_inner));
            rollback_tracking.finish();
            turn_over(&undone);
        }))?;
        // Every write counts, on whichever connection (see `writes`), once it's there for others to read: unlike a
        // commit hook, which runs just before. Taking the place of SQLite's own hook, this checkpoints the log the
        // way that does (at 1000 pages, without waiting on readers).
        c.wal_hook(Some(move |wal: &mut rusqlite::hooks::Wal, pages| {
            // SQLite has released the writer before this hook; checkpointing is separate work.
            tracking.finish();
            changes::committed(&mut committed.lock().unwrap_or_else(std::sync::PoisonError::into_inner), &database);
            WRITES.fetch_add(1, Ordering::AcqRel);
            if pages >= 1000 {
                // As SQLite's own: a checkpoint that can't finish now is done by a later one.
                wal.checkpoint().ok();
            }
            finished(&done);
            Ok(())
        }))
    });
    // Readers don't wait for each other or for the writer (WAL), so there's room for many: searches (at most
    // READ_LANE of them, see `read`), the job workers and every other request at once.
    let pool = r2d2::Pool::builder().max_size(24).build(manager).context("open sqlite pool")?;
    Ok(pool)
}

/// How every connection to the library behaves.
fn set_up(c: &mut Connection) -> rusqlite::Result<Arc<locks::Tracked>> {
    let tracking = locks::install(c)?;
    // Transactions take the write lock when they begin. A deferred one that reads and then writes can't wait for
    // another writer (SQLite would deadlock), so it fails at once with "database is locked", busy_timeout or not:
    // two tag edits at the same moment did.
    c.set_transaction_behavior(TransactionBehavior::Immediate);
    // Waiting first: switching to WAL takes a lock, and connections opened at once must wait for it rather than
    // fail with "database is locked".
    let busy = Arc::clone(&tracking);
    c.busy_handler(Some(move |tries| wait_turn(tries, &busy)))?;
    // Statements kept compiled (`prepare_cached`): adding an asset alone takes ten, and with the library's indexes
    // and triggers, compiling one can take longer than running it.
    c.set_prepared_statement_cache_capacity(48);
    // The log is used again from the start once everything in it is in the database, but never made smaller: after
    // a big import, or writes while a long search kept it from being reused, it stayed hundreds of megabytes.
    // `journal_size_limit` cuts it back to 64 MB each time it's reused. Each connection keeps 32 MB of the library's
    // pages, not SQLite's 2 MB: a look through it under load read the same pages from disk again and again, five to
    // twenty times slower than once they were kept; with the pool's 24 connections that's at most 768 MB.
    c.execute_batch(
        "PRAGMA journal_mode = WAL;
         PRAGMA synchronous = NORMAL;
         PRAGMA foreign_keys = ON;
         PRAGMA temp_store = MEMORY;
         PRAGMA journal_size_limit = 67108864;
         PRAGMA cache_size = -32768;",
    )?;
    // Also cover schema upgrades and test connections before the pool adds change tracking.
    let changed = Arc::clone(&tracking);
    c.update_hook(Some(move |_, database: &str, _: &str, _: i64| {
        if database == "main" {
            changed.changed();
        }
    }))?;
    let rolled = Arc::clone(&tracking);
    c.rollback_hook(Some(move || rolled.finish()))?;
    let committed = Arc::clone(&tracking);
    c.wal_hook(Some(move |_: &mut rusqlite::hooks::Wal, _| {
        committed.finish();
        Ok(())
    }))?;
    if c.path().is_none_or(str::is_empty) {
        let committed = Arc::clone(&tracking);
        c.commit_hook(Some(move || {
            committed.finish();
            false
        }))?;
    }
    Ok(tracking)
}

/// Try optional bookkeeping without waiting for the writer. A busy database leaves it for the next request;
/// real errors still propagate. Only for work that may safely be skipped, such as a valid session's last use.
/// Uses the library connection's busy handler. Only lock acquisition skips waiting; normal writes keep waiting.
/// The caller must not already be in a transaction.
pub(crate) fn try_write<T>(
    c: &Connection,
    f: impl FnOnce(&Connection) -> rusqlite::Result<T>,
) -> rusqlite::Result<Option<T>> {
    struct RestoreWaiting(bool);
    impl Drop for RestoreWaiting {
        fn drop(&mut self) {
            SKIP_WAIT.set(self.0);
        }
    }
    let begun = {
        let _restore = RestoreWaiting(SKIP_WAIT.replace(true));
        transaction(c, "authentication bookkeeping")
    };
    let tx = match begun {
        Ok(tx) => tx,
        Err(e) if e.sqlite_error_code() == Some(rusqlite::ErrorCode::DatabaseBusy) => return Ok(None),
        Err(e) => return Err(e),
    };
    let out = f(&tx)?;
    tx.commit()?;
    Ok(Some(out))
}

/// How long a write waits with no other write finishing before giving up with "database is locked": whatever holds
/// the database is stuck, or is another program. However long it waits while others finish, it waits on: a busy
/// machine makes every write slower, and that's no reason to fail one.
const WAIT_FOR_WRITE: Duration = Duration::from_secs(30);

/// How often a waiting write looks again, should nobody wake it.
const LOOK_AGAIN: Duration = Duration::from_millis(20);

/// Whose turn it is to write.
struct Turn {
    /// Writes since the server started (on any database), bumped as each finishes.
    writes: u64,
    /// When a write last waited for another to finish: one still waiting looks again at least every [`LOOK_AGAIN`].
    waited: Option<Instant>,
}

/// [`Turn`], and a signal for the writers waiting theirs.
static TURN: (Mutex<Turn>, Condvar) = (Mutex::new(Turn { writes: 0, waited: None }), Condvar::new());

fn turn() -> std::sync::MutexGuard<'static, Turn> {
    TURN.0.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
}

thread_local! {
    /// An optional bookkeeping write tries once; the next request can try again.
    static SKIP_WAIT: Cell<bool> = const { Cell::new(false) };
    /// When the write this thread is trying to start began waiting.
    static WAITING_SINCE: Cell<Option<Instant>> = const { Cell::new(None) };
    /// How many writes had finished ([`Turn::writes`]) when this thread's waiting write last saw one finish, and when.
    static LAST_PROGRESS: Cell<Option<(u64, Instant)>> = const { Cell::new(None) };
    /// Whether the write this thread is trying to start has said in the log that it's been kept waiting.
    static SAID_WAITING: Cell<bool> = const { Cell::new(false) };
}

/// Waiting for another connection's write to finish (SQLite's busy handler; `tries` counts from 0 per write). A
/// write that finishes wakes the waiters at once, where SQLite's busy timeout sleeps up to 100 ms between looks, so
/// under a steady run of short writes a waiter could miss every gap between them. It gives up only once no write has
/// finished for [`WAIT_FOR_WRITE`]. (Writes on any database count, as the handler can't tell which it's waiting on:
/// there's one in the server, and in tests, which open many, that only ever makes a write wait longer.)
fn wait_turn(tries: i32, tracking: &locks::Tracked) -> bool {
    tracking.blocked();
    if SKIP_WAIT.get() {
        return false;
    }
    let now = Instant::now();
    let mut turn = turn();
    let first = tries == 0 || WAITING_SINCE.get().is_none();
    if first {
        WAITING_SINCE.set(Some(now));
        SAID_WAITING.set(false);
    }
    let since = WAITING_SINCE.get().unwrap_or(now);
    let progress = match LAST_PROGRESS.get() {
        Some((writes, at)) if !first && writes == turn.writes => at,
        _ => {
            LAST_PROGRESS.set(Some((turn.writes, now)));
            now
        }
    };
    let waited = now - since;
    let gave_up = now - progress >= WAIT_FOR_WRITE;
    if gave_up || (waited >= SLOW && !SAID_WAITING.replace(true)) {
        tracking.waiting(waited, gave_up);
    }
    if gave_up {
        return false;
    }
    turn.waited = Some(now);
    // A write that finished just before this began waiting, or one by another process, wakes nobody: look again
    // soon regardless.
    drop(TURN.1.wait_timeout(turn, LOOK_AGAIN));
    true
}

/// A write was undone: whoever's waiting can go. (`written` counts the writes finished on its database.)
fn turn_over(written: &AtomicU64) {
    written.fetch_add(1, Ordering::AcqRel);
    let mut turn = turn();
    turn.writes += 1;
    drop(turn);
    TURN.1.notify_all();
}

/// A write finished, and if another is waiting, it goes next. Woken, a waiter still has to be given a core before it
/// can begin, while the writer that just finished is running already and usually begins its next first: on a busy
/// machine, writers going one after another (an import's) kept a tag edit waiting until it gave up. So this one
/// steps aside until another write finishes, or a waiter has had time to look again. Whether one is waiting is told
/// by when one last looked, which can't be left behind by a write that ended some way no hook sees.
///
/// `written` counts the writes finished on its database: it's another write there that ends the wait, not one on
/// another database. (There's one in the server, but tests open many at once, and with every other test's writes
/// ending it, a write stepped aside for no time at all and the stress test's waiting writers kept missing their turn.)
fn finished(written: &AtomicU64) {
    // Counted before taking the lock: one stepping aside checks the count with it held, so this can't be missed.
    let this = written.fetch_add(1, Ordering::AcqRel) + 1;
    let mut turn = turn();
    turn.writes += 1;
    TURN.1.notify_all();
    if turn.waited.is_some_and(|at| at.elapsed() < 2 * LOOK_AGAIN) {
        drop(TURN.1.wait_timeout_while(turn, LOOK_AGAIN, |_| written.load(Ordering::Acquire) == this));
    } else {
        drop(turn);
    }
}

/// How long one slice of a long run of writes holds the database (see [`Slices`]).
const SLICE: Duration = Duration::from_millis(100);

/// A long run of writes (a big pack's materials, say) in short transactions, so the other writers waiting meanwhile
/// (someone saving a setting) get a turn every [`SLICE`] rather than once it's all done. Each slice is all or
/// nothing; the run as a whole isn't, so it must be fine for others to see it partly done.
pub(crate) struct Slices<'c> {
    conn: &'c Connection,
    tx: Option<Write<'c>>,
    operation: &'static str,
    since: Instant,
}

impl<'c> Slices<'c> {
    pub(crate) fn new(conn: &'c Connection, operation: &'static str) -> Self {
        Self { conn, tx: None, operation, since: Instant::now() }
    }

    /// The transaction to write in next: a new one once the last has held the database for a slice.
    pub(crate) fn tx(&mut self) -> Result<&Write<'c>> {
        if self.since.elapsed() >= SLICE {
            self.turn()?;
        }
        if self.tx.is_none() {
            self.tx = Some(transaction(self.conn, self.operation)?);
            self.since = Instant::now();
        }
        Ok(self.tx.as_ref().expect("just begun"))
    }

    /// Commit what's written so far, and give any writer waiting a moment to go first.
    pub(crate) fn turn(&mut self) -> Result<()> {
        let Some(tx) = self.tx.take() else { return Ok(()) };
        tx.commit()?;
        // The commit woke the waiters (see `turn_over`), but this thread would usually begin again before they look:
        // wait for one of them to finish, or a few milliseconds if nobody's waiting.
        let seen = turn();
        let at = seen.writes;
        drop(TURN.1.wait_timeout_while(seen, Duration::from_millis(5), |t| t.writes == at));
        Ok(())
    }

    /// [`Self::turn`], and name what's written from here on `operation`: a step over a whole pack that holds the
    /// database too long is then named for itself, not for the run it's part of.
    pub(crate) fn step(&mut self, operation: &'static str) -> Result<()> {
        self.turn()?;
        self.operation = operation;
        Ok(())
    }

    /// Commit the last slice.
    pub(crate) fn commit(mut self) -> Result<()> {
        match self.tx.take() {
            Some(tx) => Ok(tx.commit()?),
            None => Ok(()),
        }
    }
}

/// How many times the library has been written to since the server started.
static WRITES: AtomicU64 = AtomicU64::new(0);

/// [`WRITES`]: what's worked out from the library and kept (a search's counts, say) is good while this stays the same.
pub(crate) fn writes() -> u64 {
    WRITES.load(Ordering::Acquire)
}

/// Database work that takes this long gets a warning in the log naming it.
const SLOW: Duration = locks::LIMIT;

/// Deletes the rows of `table` (as `alias`) whose `key` is one of `keys`, while `still` holds for them, a few hundred
/// to a write, each named `operation`. For leftovers found by a read first: one `DELETE ... WHERE NOT EXISTS` over a
/// whole table held the write lock for as long as it took to look through it.
pub(crate) fn delete_leftovers(
    c: &Connection,
    operation: &'static str,
    (table, alias, key): (&str, &str, &str),
    still: &str,
    keys: &[String],
) -> Result<()> {
    const STEP: usize = 500;
    let sql = format!("DELETE FROM {table} AS {alias} WHERE {key} IN (SELECT value FROM json_each(?1)) AND {still}");
    for step in keys.chunks(STEP) {
        let tx = transaction(c, operation)?;
        tx.execute(&sql, [serde_json::to_string(step)?])?;
        tx.commit()?;
    }
    Ok(())
}

/// Run blocking DB work off the async runtime, in the language of the request it's for.
pub(crate) async fn call<T, F>(pool: &Pool, f: F) -> Result<T>
where
    T: Send + 'static,
    F: FnOnce(&mut Conn) -> Result<T> + Send + 'static,
{
    let pool = pool.clone();
    let language = crate::i18n::current();
    // Logs from here carry the request that asked, and work that holds the database for seconds says where it's
    // from (its closure's name is its caller's), so a "database is locked" can be traced to whoever held the lock.
    let span = tracing::Span::current();
    let asked = Instant::now();
    crate::profiler::db(tokio::task::spawn_blocking(move || {
        span.in_scope(|| {
            crate::i18n::blocking(language, || {
                let mut conn = connection(&pool, asked)?;
                timed(&mut conn, f)
            })
        })
    }))
    .await?
}

/// A connection from the pool, warning in the log when the work asking for it (at `asked`) waited long for a thread to
/// run on or a connection to run with: then the server has more to do than it has room for, and everything waits.
fn connection(pool: &Pool, asked: Instant) -> Result<Conn> {
    let began = Instant::now();
    let conn = pool.get();
    let (thread, connection) = (began - asked, began.elapsed());
    if thread + connection >= WAITED {
        let state = pool.state();
        tracing::warn!(
            thread_secs = thread.as_secs_f32(),
            connection_secs = connection.as_secs_f32(),
            connections = state.connections,
            idle = state.idle_connections,
            "database work waited to begin"
        );
    }
    Ok(conn?)
}

/// See [`connection`].
const WAITED: Duration = Duration::from_secs(2);

/// Run `f`, warning in the log when it held the database for [`SLOW`] or more.
fn timed<T, F: FnOnce(&mut Conn) -> Result<T>>(conn: &mut Conn, f: F) -> Result<T> {
    let span = tracing::info_span!("database_work", operation = std::any::type_name::<F>());
    let _entered = span.enter();
    let started = Instant::now();
    let out = f(conn);
    let out = if out
        .as_ref()
        .err()
        .and_then(|e| e.downcast_ref::<rusqlite::Error>())
        .is_some_and(|e| e.sqlite_error_code() == Some(rusqlite::ErrorCode::DatabaseBusy))
    {
        out.with_context(|| locks::blocked_by(conn))
    } else {
        out
    };
    let took = started.elapsed();
    if took >= SLOW {
        tracing::warn!(work = std::any::type_name::<F>(), secs = took.as_secs_f32(), "slow database work");
    }
    out
}

/// How many searches run at once. Past that they wait their turn, so however many a browser asks for (scrolling a
/// big library asks for a page of tiles at a time) they never take every connection: the other requests and the
/// imports always find one.
const READ_LANE: usize = 6;
static READS: tokio::sync::Semaphore = tokio::sync::Semaphore::const_new(READ_LANE);

/// [`call`] for reading that a request can walk away from, like a search: it waits its turn (see [`READ_LANE`]),
/// and once the request is gone (the browser moved on to another search, or was closed) it's stopped where it is,
/// or never started. Only for reading: work stopped halfway is undone.
pub(crate) async fn read<T, F>(pool: &Pool, f: F) -> Result<T>
where
    T: Send + 'static,
    F: FnOnce(&mut Conn) -> Result<T> + Send + 'static,
{
    let _turn = READS.acquire().await?;
    let pool = pool.clone();
    let language = crate::i18n::current();
    let span = tracing::Span::current();
    let mut walked = Walked(Arc::new(Watch::default()), false);
    let watch = Arc::clone(&walked.0);
    let asked = Instant::now();
    let out = crate::profiler::db(tokio::task::spawn_blocking(move || {
        span.in_scope(|| {
            crate::i18n::blocking(language, || {
                let mut conn = connection(&pool, asked)?;
                *watch.handle.lock().unwrap_or_else(std::sync::PoisonError::into_inner) =
                    Some(conn.get_interrupt_handle());
                // Gone before the handle was there to stop it with: don't start.
                let out = if watch.gone.load(Ordering::Acquire) {
                    bail!("the request was dropped")
                } else {
                    timed(&mut conn, f)
                };
                // Taken back before the connection goes back to the pool, so a late stop can't land on someone
                // else's work.
                watch.handle.lock().unwrap_or_else(std::sync::PoisonError::into_inner).take();
                out
            })
        })
    }))
    .await;
    walked.1 = true;
    out?
}

/// Whether the request a [`read`] is for went away, and how to stop the work it was doing.
#[derive(Default)]
struct Watch {
    gone: AtomicBool,
    handle: Mutex<Option<InterruptHandle>>,
}

/// Dropped with its request: unless the work finished (`.1`), it's stopped.
struct Walked(Arc<Watch>, bool);

impl Drop for Walked {
    fn drop(&mut self) {
        if self.1 {
            return;
        }
        self.0.gone.store(true, Ordering::Release);
        if let Some(h) = self.0.handle.lock().unwrap_or_else(std::sync::PoisonError::into_inner).as_ref() {
            h.interrupt();
        }
    }
}

/// An empty library with the whole schema, for other modules' tests.
#[cfg(test)]
pub(crate) fn test_library() -> Connection {
    let dir = tempfile::tempdir().expect("temp dir");
    let mut conn = Connection::open_in_memory().expect("in-memory database");
    set_up(&mut conn).expect("connection tracking");
    migrate(&mut conn, dir.path(), MIGRATIONS).expect("schema");
    conn
}

/// Keep what searches keep of the library up to date as it's written to (see [`search::keep_up`]): at once, so the
/// first search after the server starts needn't read the whole library, then every few seconds after a write.
/// What searches keep has been read since the server started (see [`keep_searches_up`]).
static SEARCHES_UP: AtomicBool = AtomicBool::new(false);

/// Waits until what searches keep has been read since the server started, or `at_most`, whichever comes first: the
/// other work over the whole library at startup goes after it, rather than all reading a cold database at once.
pub(crate) async fn searches_up(at_most: Duration) {
    let until = Instant::now() + at_most;
    while !SEARCHES_UP.load(Ordering::Acquire) && Instant::now() < until {
        tokio::time::sleep(Duration::from_millis(250)).await;
    }
}

pub(crate) async fn keep_searches_up(state: crate::AppState) {
    let mut seen = None;
    loop {
        let writes = library_writes();
        if seen != Some(writes) {
            match read(&state.pool, |c| keep_up(c)).await {
                Ok(()) => {
                    seen = Some(writes);
                    SEARCHES_UP.store(true, Ordering::Release);
                }
                Err(e) => tracing::debug!(error = %format!("{e:#}"), "could not bring searches up to date"),
            }
        }
        tokio::time::sleep(Duration::from_secs(3)).await;
    }
}
