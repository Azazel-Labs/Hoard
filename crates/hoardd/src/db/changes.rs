//! What each write to the library changed, so what's kept from it (a search's tags, say) can be put right where it
//! changed rather than worked out again from the whole library, and isn't thrown away for writes that don't touch
//! what it's from at all (a job's progress, someone signing in).
//!
//! Each connection notes what its transaction changes as it goes (see [`watch`]), forgets it if the transaction is
//! rolled back, and once it's committed, adds it to [`JOURNAL`] (see `super::open`).

use std::collections::{HashSet, VecDeque};
use std::fmt::Write as _;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex, PoisonError};

use rusqlite::Connection;
use rusqlite::functions::FunctionFlags;

/// Tables whose rows don't change what a search finds or counts: writing only to these leaves what's kept from
/// searches as it was. Any table not here counts as the library changing.
const NOT_SEARCHED: &[&str] = &[
    "access_tokens",
    "token_claims",
    "achievements",
    "asset_history",
    "derivatives",
    "embeddings",
    "embeddings_by_model",
    "issues",
    "jobs",
    "kept_formats",
    "look_embeddings",
    "looks",
    "maintenance_runs",
    "oauth_clients",
    "oauth_grants",
    "saved_searches",
    "sessions",
    "settings",
    "skipped_files",
    "skipped_folders",
    "sound_embeddings",
    "sounds",
    "upload_files",
    "upload_meta",
    "upload_parts",
    "usage_ask",
    "users",
];

/// The most assets one [`Changed`] names before it gives up and says only that it's [`Changed::too_much`]: past
/// this, working out again from the whole library is about as quick as putting each one right.
const MOST: usize = 50_000;

/// What some writes to the library changed, as far as what's kept from it needs to know.
#[derive(Default, Clone, Debug)]
pub(crate) struct Changed {
    /// Assets whose tags changed, by id.
    pub(crate) tagged: HashSet<String>,
    /// Assets added, changed or removed, by row.
    pub(crate) rows: HashSet<i64>,
    /// The tag tree changed.
    pub(crate) tree: bool,
    /// Assets whose part of what a search keeps of every asset (see `search::Facts`) may have changed, by row: added,
    /// removed, or with a new kind, pack, place in the library, or whether it's archived or supports another.
    pub(crate) fact_rows: HashSet<i64>,
    /// Of [`Self::fact_rows`], those added, removed, or moved in browsing's order (their time or path changed).
    pub(crate) placed: HashSet<i64>,
    /// Assets whose part of what a search keeps may have changed because another did, by id, with the materials they
    /// own (see `search::SUPPORTING`): one added or removed, or one a take is of.
    pub(crate) fact_ids: HashSet<String>,
    /// What a search keeps of every asset changed for more of them than are named: a pack was archived or brought
    /// back.
    pub(crate) facts: bool,
    /// More changed than is named here: everything kept has to be worked out again.
    pub(crate) too_much: bool,
}

impl Changed {
    fn add(&mut self, other: &Changed) {
        self.tree |= other.tree;
        self.facts |= other.facts;
        self.too_much |= other.too_much;
        if !self.too_much {
            self.tagged.extend(other.tagged.iter().cloned());
            self.rows.extend(&other.rows);
            self.fact_rows.extend(&other.fact_rows);
            self.placed.extend(&other.placed);
            self.fact_ids.extend(other.fact_ids.iter().cloned());
        }
        self.check_size();
    }

    fn check_size(&mut self) {
        if self.too_much || self.size() > MOST {
            *self = Changed { tree: self.tree, facts: self.facts, too_much: true, ..Changed::default() };
        }
    }

    fn size(&self) -> usize {
        self.tagged.len() + self.rows.len() + self.fact_rows.len() + self.fact_ids.len()
    }
}

/// What one connection's transaction has changed so far.
#[derive(Default)]
pub(crate) struct Pending {
    pub(super) owner: Option<Arc<super::locks::Tracked>>,
    changed: Changed,
    /// It wrote to a table a search reads (anything not [`NOT_SEARCHED`]).
    library: bool,
    /// A hook saw any row of the library's database change.
    seen: bool,
}

impl Pending {
    pub(super) fn with_owner(owner: Arc<super::locks::Tracked>) -> Self {
        Self { owner: Some(owner), ..Self::default() }
    }
}

/// Have this connection note what each of its transactions changes in `pending`. SQLite's update hook sees rows of
/// tables with rowids change (`assets`), but not of those without (`asset_tags`, `tag_parents`): a temporary trigger
/// on each of those notes them instead. (SQLite's pre-update hook sees both, but needs a C toolchain's libclang to
/// build.) The triggers are on the tables there are when the connection opens, so it must open once the schema is up
/// to date.
pub(crate) fn watch(c: &mut Connection, pending: &Arc<Mutex<Pending>>) -> rusqlite::Result<()> {
    let seen = Arc::clone(pending);
    c.update_hook(Some(move |_, db: &str, table: &str, row: i64| {
        row_changed(&mut seen.lock().unwrap_or_else(PoisonError::into_inner), db, table, row);
    }))?;
    let seen = Arc::clone(pending);
    // Not SQLITE_DIRECTONLY: the triggers call it.
    c.create_scalar_function("hoard_noted", 2, FunctionFlags::SQLITE_UTF8, move |f| {
        let table: String = f.get(0)?;
        let asset: Option<String> = f.get(1)?;
        noted(&mut seen.lock().unwrap_or_else(PoisonError::into_inner), &table, asset);
        Ok(rusqlite::types::Null)
    })?;
    let seen = Arc::clone(pending);
    c.create_scalar_function("hoard_fact", 3, FunctionFlags::SQLITE_UTF8, move |f| {
        let (row, placed, id) = (f.get(0)?, f.get(1)?, f.get(2)?);
        fact_noted(&mut seen.lock().unwrap_or_else(PoisonError::into_inner), row, placed, id);
        Ok(rusqlite::types::Null)
    })?;
    let tables: Vec<String> = c
        .prepare(
            "SELECT name FROM pragma_table_list
             WHERE schema = 'main' AND type = 'table' AND wr = 1 AND name NOT LIKE 'sqlite_%'",
        )?
        .query_map([], |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    let mut sql = String::new();
    for t in tables {
        // Which asset, where a table's rows are an asset's.
        let key = |row: &str| if t == "asset_tags" { format!("{row}.asset_id") } else { "NULL".to_owned() };
        let (new, old) = (key("new"), key("old"));
        let _ = write!(
            sql,
            "CREATE TEMP TRIGGER IF NOT EXISTS \"noted_{t}_added\" AFTER INSERT ON main.\"{t}\"
               BEGIN SELECT hoard_noted('{t}', {new}); END;
             CREATE TEMP TRIGGER IF NOT EXISTS \"noted_{t}_changed\" AFTER UPDATE ON main.\"{t}\"
               BEGIN SELECT hoard_noted('{t}', {old}), hoard_noted('{t}', {new}); END;
             CREATE TEMP TRIGGER IF NOT EXISTS \"noted_{t}_removed\" AFTER DELETE ON main.\"{t}\"
               BEGIN SELECT hoard_noted('{t}', {old}); END;\n"
        );
    }
    sql.push_str(FACT_TRIGGERS);
    c.execute_batch(&sql)
}

/// Triggers noting what a search keeps of each asset changing (see [`Changed::fact_rows`]), which the update hook
/// can't tell apart from what it doesn't keep (a thumbnail made, a rating). Whether an asset supports another depends
/// on the asset its meta says it's owned by being there (a material's model), and on there being a take of it (an
/// animation's) or a piece of it (a model's): adding or removing any, or a take or piece changing what it's of,
/// changes what's kept of that one too. Which of a file's takes is its first (see `search::LATER_TAKE`) depends on
/// the others: one added, removed, moved or archived changes what's kept of each of them. (Ids go as text, as the
/// library compares them with its ids.) An archived pack's assets are all out of the library:
/// one archived, brought back, or added or removed archived changes what's kept of every one of them.
const FACT_TRIGGERS: &str = "
    CREATE TEMP TRIGGER IF NOT EXISTS noted_assets_added AFTER INSERT ON main.assets
      BEGIN SELECT hoard_fact(new.rowid, 1, new.id),
                   hoard_fact(NULL, 0, CAST(json_extract(new.meta, '$.take_of') AS TEXT)),
                   hoard_fact(NULL, 0, CAST(json_extract(new.meta, '$.piece_of') AS TEXT)); END;
    CREATE TEMP TRIGGER IF NOT EXISTS noted_assets_removed AFTER DELETE ON main.assets
      BEGIN SELECT hoard_fact(old.rowid, 1, old.id),
                   hoard_fact(NULL, 0, CAST(json_extract(old.meta, '$.take_of') AS TEXT)),
                   hoard_fact(NULL, 0, CAST(json_extract(old.meta, '$.piece_of') AS TEXT)); END;
    CREATE TEMP TRIGGER IF NOT EXISTS noted_assets_changed
      AFTER UPDATE OF id, pack_id, kind, ext, path, created_at, archived_at, supports, fts_row ON main.assets
      BEGIN SELECT hoard_fact(new.rowid, old.created_at IS NOT new.created_at OR old.path IS NOT new.path,
                              NULLIF(old.id, new.id)),
                   hoard_fact(NULL, 0, NULLIF(new.id, old.id)); END;
    CREATE TEMP TRIGGER IF NOT EXISTS noted_assets_meta AFTER UPDATE OF meta ON main.assets
      WHEN json_extract(old.meta, '$.take_of') IS NOT json_extract(new.meta, '$.take_of')
        OR json_extract(old.meta, '$.piece_of') IS NOT json_extract(new.meta, '$.piece_of')
        OR json_extract(old.meta, '$.owned_by') IS NOT json_extract(new.meta, '$.owned_by')
      BEGIN SELECT hoard_fact(new.rowid, 0, CAST(json_extract(old.meta, '$.take_of') AS TEXT)),
                   hoard_fact(NULL, 0, CAST(json_extract(new.meta, '$.take_of') AS TEXT)),
                   hoard_fact(NULL, 0, CAST(json_extract(old.meta, '$.piece_of') AS TEXT)),
                   hoard_fact(NULL, 0, CAST(json_extract(new.meta, '$.piece_of') AS TEXT)); END;
    CREATE TEMP TRIGGER IF NOT EXISTS noted_takes_added AFTER INSERT ON main.assets
      WHEN json_extract(new.meta, '$.take_of') IS NOT NULL
      BEGIN SELECT hoard_fact(t.rowid, 0, NULL) FROM main.assets t
              WHERE json_extract(t.meta, '$.take_of') = json_extract(new.meta, '$.take_of'); END;
    CREATE TEMP TRIGGER IF NOT EXISTS noted_takes_removed AFTER DELETE ON main.assets
      WHEN json_extract(old.meta, '$.take_of') IS NOT NULL
      BEGIN SELECT hoard_fact(t.rowid, 0, NULL) FROM main.assets t
              WHERE json_extract(t.meta, '$.take_of') = json_extract(old.meta, '$.take_of'); END;
    CREATE TEMP TRIGGER IF NOT EXISTS noted_takes_changed AFTER UPDATE OF path, archived_at, meta ON main.assets
      WHEN (json_extract(old.meta, '$.take_of') IS NOT NULL OR json_extract(new.meta, '$.take_of') IS NOT NULL)
        AND (old.path IS NOT new.path OR old.archived_at IS NOT new.archived_at
             OR json_extract(old.meta, '$.take_of') IS NOT json_extract(new.meta, '$.take_of'))
      BEGIN SELECT hoard_fact(t.rowid, 0, NULL) FROM main.assets t
              WHERE json_extract(t.meta, '$.take_of') IN (json_extract(old.meta, '$.take_of'),
                                                          json_extract(new.meta, '$.take_of')); END;
    CREATE TEMP TRIGGER IF NOT EXISTS noted_packs_added AFTER INSERT ON main.packs
      WHEN new.archived_at IS NOT NULL
      BEGIN SELECT hoard_noted('packs', NULL); END;
    CREATE TEMP TRIGGER IF NOT EXISTS noted_packs_removed AFTER DELETE ON main.packs
      WHEN old.archived_at IS NOT NULL
      BEGIN SELECT hoard_noted('packs', NULL); END;
    CREATE TEMP TRIGGER IF NOT EXISTS noted_packs_changed AFTER UPDATE OF id, archived_at ON main.packs
      WHEN old.id IS NOT new.id OR old.archived_at IS NOT new.archived_at
      BEGIN SELECT hoard_noted('packs', NULL); END;
";

/// A row of a table with rowids was added, changed or removed (SQLite's update hook).
/// A row of the library changed: the first in a transaction is its write beginning (see `super::began_writing`).
fn seen(pending: &mut Pending) {
    if !pending.seen {
        pending.seen = true;
        if let Some(owner) = &pending.owner {
            owner.changed();
        }
    }
}

fn row_changed(pending: &mut Pending, db: &str, table: &str, row: i64) {
    // Temporary tables (a search's own, see `search_ranked`) aren't the library.
    if db != "main" {
        return;
    }
    seen(pending);
    if NOT_SEARCHED.contains(&table) {
        return;
    }
    pending.library = true;
    let changed = &mut pending.changed;
    if changed.too_much {
        return;
    }
    if table == "assets" {
        changed.rows.insert(row);
    }
    changed.check_size();
}

/// A row of a table without rowids was added, changed or removed (one of [`watch`]'s triggers), with the asset's id
/// for an asset's tags.
fn noted(pending: &mut Pending, table: &str, asset: Option<String>) {
    seen(pending);
    if NOT_SEARCHED.contains(&table) {
        return;
    }
    pending.library = true;
    let changed = &mut pending.changed;
    if changed.too_much {
        return;
    }
    match table {
        "asset_tags" => match asset {
            Some(id) => {
                changed.tagged.insert(id);
            }
            None => changed.too_much = true,
        },
        "tag_parents" => changed.tree = true,
        "packs" => changed.facts = true,
        _ => {}
    }
    changed.check_size();
}

/// What a search keeps of an asset may have changed (one of [`FACT_TRIGGERS`]): of the one at `row`, `placed` if it
/// was added, removed or moved, and of the one with `id` and those it owns.
fn fact_noted(pending: &mut Pending, row: Option<i64>, placed: bool, id: Option<String>) {
    seen(pending);
    pending.library = true;
    let changed = &mut pending.changed;
    if changed.too_much {
        return;
    }
    if let Some(row) = row {
        changed.fact_rows.insert(row);
        if placed {
            changed.placed.insert(row);
        }
    }
    if let Some(id) = id {
        changed.fact_ids.insert(id);
    }
    changed.check_size();
}

/// The transaction was rolled back: what it changed never happened.
pub(crate) fn rolled_back(pending: &mut Pending) {
    *pending = Pending { owner: pending.owner.take(), ..Default::default() };
}

/// How many recent writes to the library [`JOURNAL`] keeps what changed of.
const KEPT: usize = 512;
/// The most assets [`JOURNAL`] names in all, once it has more than one write.
const KEPT_ASSETS: usize = 4 * MOST;

/// What each recent write to the library changed, with its number ([`library_writes`] once it was made) and the
/// database it was to (its path), oldest first. (Shared, so what's read from it is put together once it's let go:
/// each write waits for it to commit.) The server has one database, but tests open many at once, and another's row
/// numbers among what changed would be put right for no reason.
static JOURNAL: Mutex<VecDeque<Noted>> = Mutex::new(VecDeque::new());

/// A write's number, the database it was to and what it changed (see [`JOURNAL`]).
type Noted = (u64, Arc<str>, Arc<Changed>);

/// How many writes to the library (see [`NOT_SEARCHED`]) there have been since the server started.
static LIBRARY_WRITES: AtomicU64 = AtomicU64::new(0);

/// What's kept from the library (a search's counts, say) is good while this stays the same. Unlike
/// [`super::writes`], writes to tables a search doesn't read don't count.
pub(crate) fn library_writes() -> u64 {
    LIBRARY_WRITES.load(Ordering::Acquire)
}

/// The transaction was committed (SQLite's WAL hook) to `database` (its path): what it changed is there for others to
/// read.
pub(crate) fn committed(pending: &mut Pending, database: &Arc<str>) {
    let owner = pending.owner.clone();
    let Pending { mut changed, mut library, seen, .. } =
        std::mem::replace(pending, Pending { owner, ..Default::default() });
    // Nothing a hook sees (the schema changing, say): it could have been anything.
    if !seen {
        library = true;
        changed.too_much = true;
        changed.check_size();
    }
    if !library {
        return;
    }
    let mut journal = JOURNAL.lock().unwrap_or_else(PoisonError::into_inner);
    // In the journal before it's counted, so whoever reads the count finds what changed up to it.
    let number = LIBRARY_WRITES.load(Ordering::Acquire) + 1;
    journal.push_back((number, Arc::clone(database), Arc::new(changed)));
    let mut size: usize = journal.iter().map(|(_, _, c)| c.size()).sum();
    while journal.len() > KEPT || (journal.len() > 1 && size > KEPT_ASSETS) {
        if let Some((_, _, c)) = journal.pop_front() {
            size -= c.size();
        }
    }
    LIBRARY_WRITES.store(number, Ordering::Release);
}

/// What changed in the library at `database` (its path, as its connections give it) after the `from`th write, up to
/// and including the `to`th, or `None` if that's no longer known (it was too long ago).
pub(crate) fn since(database: &str, from: u64, to: u64) -> Option<Changed> {
    let mut changed = Changed::default();
    if from >= to {
        return Some(changed);
    }
    let writes: Vec<Arc<Changed>> = {
        let journal = JOURNAL.lock().unwrap_or_else(PoisonError::into_inner);
        // Everything after `from` has to be there.
        if journal.front().is_none_or(|(n, _, _)| *n > from + 1) {
            return None;
        }
        journal
            .iter()
            .filter(|(n, d, _)| *n > from && *n <= to && **d == *database)
            .map(|(_, _, c)| Arc::clone(c))
            .collect()
    };
    for c in writes {
        changed.add(&c);
        if changed.too_much {
            break;
        }
    }
    Some(changed)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What changed in the library at `path` since `before`.
    fn last(path: &str, before: u64) -> Changed {
        since(path, before, library_writes()).unwrap()
    }

    // Other tests write to libraries of their own meanwhile: what they change is left out.
    #[test]
    fn notes_what_a_committed_write_changed_and_forgets_a_rolled_back_one() {
        let dir = tempfile::tempdir().unwrap();
        let pool = super::super::open(&dir.path().join("hoard.db"), &dir.path().join("backups")).unwrap();
        let conn = pool.get().unwrap();
        let path = conn.path().unwrap().to_owned();
        conn.execute_batch(
            "INSERT INTO packs (id, name, status, created_at) VALUES ('p', 'P', 'ready', 'x');
             INSERT INTO blobs (hash, size, created_at) VALUES ('b', 1, 'x');
             INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, created_at, updated_at)
               VALUES ('journal-1', 'p', 'b', 'a1.png', 'a1', 'png', 'texture', 'x', 'x'),
                      ('journal-2', 'p', 'b', 'a2.png', 'a2', 'png', 'texture', 'x', 'x');",
        )
        .unwrap();
        let row = |id: &str| conn.query_row("SELECT rowid FROM assets WHERE id = ?1", [id], |r| r.get::<_, i64>(0));
        let (a1, a2) = (row("journal-1").unwrap(), row("journal-2").unwrap());

        let before = library_writes();
        conn.execute("INSERT INTO asset_tags (asset_id, tag, source) VALUES ('journal-1', 'red', 'x')", []).unwrap();
        let changed = last(&path, before);
        assert!(changed.tagged.contains("journal-1"));
        assert!(!changed.tagged.contains("journal-2"));

        // Rolled back, nothing changed.
        let before = library_writes();
        {
            let tx = crate::db::transaction(
                &conn,
                "db::changes::notes_what_a_committed_write_changed_and_forgets_a_rolled_back_one",
            )
            .unwrap();
            tx.execute("INSERT INTO asset_tags (asset_id, tag, source) VALUES ('journal-2', 'blue', 'x')", []).unwrap();
            tx.rollback().unwrap();
        }
        conn.execute("UPDATE assets SET name = 'one' WHERE id = 'journal-1'", []).unwrap();
        let changed = last(&path, before);
        assert!(!changed.tagged.contains("journal-2"));
        assert!(changed.rows.contains(&a1));
        let before = library_writes();
        conn.execute("UPDATE assets SET kind = 'model' WHERE id = 'journal-2'", []).unwrap();
        let changed = last(&path, before);
        assert!(changed.fact_rows.contains(&a2), "a kind is something a search keeps");
        assert!((!changed.placed.contains(&a2) && !changed.facts));
        let before = library_writes();
        conn.execute(
            "UPDATE assets SET name = 'two', meta = '{\"take_of\": \"journal-1\"}' WHERE id = 'journal-2'",
            [],
        )
        .unwrap();
        let changed = last(&path, before);
        assert!(changed.fact_ids.contains("journal-1"), "what a take is of");
        let before = library_writes();
        conn.execute("UPDATE packs SET archived_at = 'x' WHERE id = 'p'", []).unwrap();
        let changed = last(&path, before);
        assert!(changed.facts, "every asset of the pack");
        conn.execute("UPDATE packs SET archived_at = NULL WHERE id = 'p'", []).unwrap();

        // An asset removed takes its tags with it; the tree changing is noted.
        let before = library_writes();
        conn.execute_batch(
            "BEGIN; DELETE FROM assets WHERE id = 'journal-1'; UPDATE assets SET name = 'two' WHERE id = 'journal-2';
             INSERT INTO tag_parents (tag, parent) VALUES ('red', 'warm'); COMMIT;",
        )
        .unwrap();
        let changed = last(&path, before);
        assert!(changed.tagged.contains("journal-1"));
        assert!((changed.rows.contains(&a1) && changed.rows.contains(&a2)));
        assert!((changed.placed.contains(&a1) && changed.fact_ids.contains("journal-1")));
        assert!(changed.tree);
    }

    #[test]
    fn what_was_too_long_ago_is_not_known() {
        let mut journal = VecDeque::from([(5, Arc::from("old.db"), Arc::new(Changed::default()))]);
        std::mem::swap(&mut journal, &mut *JOURNAL.lock().unwrap());
        // (Put back at once: other tests use it.)
        let (old, now) = (since("old.db", 3, 5), since("old.db", 4, 5));
        std::mem::swap(&mut journal, &mut *JOURNAL.lock().unwrap());
        assert!(old.is_none());
        assert!(now.is_some());
    }
}
