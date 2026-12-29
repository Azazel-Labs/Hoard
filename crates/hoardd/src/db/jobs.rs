//! The job queue.

use anyhow::Result;
use rusqlite::{Connection, OptionalExtension, params};

use super::now;

/// Whether a job of this kind (for this pack, if given) is waiting or running, optionally only one whose payload
/// has `field` set to `value`.
pub(crate) fn job_pending(
    conn: &Connection,
    kind: &str,
    pack_id: Option<&str>,
    field: Option<(&str, i64)>,
) -> Result<bool> {
    let (path, value) = match field {
        Some((f, v)) => (Some(format!("$.{f}")), Some(v)),
        None => (None, None),
    };
    // Kept compiled, as are the queue's other statements: a rescan asks this for every pack, and the workers claim
    // and finish jobs all day.
    Ok(conn
        .prepare_cached(
            "SELECT EXISTS (SELECT 1 FROM jobs WHERE kind = ?1 AND status IN ('queued', 'running')
                              AND (?2 IS NULL OR pack_id = ?2)
                              AND (?3 IS NULL OR json_extract(payload, ?3) = ?4))",
        )?
        .query_row(params![kind, pack_id, path, value], |r| r.get(0))?)
}

/// Whether a job of this kind (for this pack, if given) is waiting to start. One running may have passed what changed,
/// so it doesn't count.
pub(crate) fn job_waiting(conn: &Connection, kind: &str, pack_id: Option<&str>) -> Result<bool> {
    Ok(conn
        .prepare_cached(
            "SELECT EXISTS (SELECT 1 FROM jobs WHERE kind = ?1 AND status = 'queued' AND (?2 IS NULL OR pack_id = ?2))",
        )?
        .query_row(params![kind, pack_id], |r| r.get(0))?)
}

/// Run `f` with no other writer able to come between what it reads and what it writes: in the transaction already
/// open, or one of its own. Looking for a job and then queueing it needs this, or two callers at once both find none.
pub(crate) fn atomically<T>(
    conn: &Connection,
    operation: &'static str,
    f: impl FnOnce(&Connection) -> Result<T>,
) -> Result<T> {
    if !conn.is_autocommit() {
        return f(conn);
    }
    let tx = super::transaction(conn, operation)?;
    let out = f(&tx)?;
    tx.commit()?;
    Ok(out)
}

/// Queue a job unless one like it is waiting to start, which will see whatever this was asked for. Returns whether it
/// did.
pub(crate) fn enqueue_once(
    conn: &Connection,
    kind: &str,
    pack_id: Option<&str>,
    payload: &serde_json::Value,
) -> Result<bool> {
    // Looked at first without the write lock: usually one is there, and nothing need wait.
    if job_waiting(conn, kind, pack_id)? {
        return Ok(false);
    }
    atomically(conn, "db::jobs::enqueue_once", |c| {
        let queue = !job_waiting(c, kind, pack_id)?;
        if queue {
            enqueue(c, kind, pack_id, payload)?;
        }
        Ok(queue)
    })
}

/// [`enqueue_once`], for work one already running covers too.
pub(crate) fn enqueue_unless_pending(
    conn: &Connection,
    kind: &str,
    pack_id: Option<&str>,
    payload: &serde_json::Value,
) -> Result<bool> {
    if job_pending(conn, kind, pack_id, None)? {
        return Ok(false);
    }
    atomically(conn, "db::jobs::enqueue_unless_pending", |c| {
        let queue = !job_pending(c, kind, pack_id, None)?;
        if queue {
            enqueue(c, kind, pack_id, payload)?;
        }
        Ok(queue)
    })
}

/// Queue a job, whatever is waiting already. For work another job would cover, use [`enqueue_once`] or
/// [`enqueue_unless_pending`]; checking first and then calling this queues it twice when two callers check at once.
pub(crate) fn enqueue(
    conn: &Connection,
    kind: &str,
    pack_id: Option<&str>,
    payload: &serde_json::Value,
) -> Result<i64> {
    let now = now();
    conn.prepare_cached(
        "INSERT INTO jobs (kind, pack_id, payload, run_after, created_at, updated_at) VALUES (?1, ?2, ?3, ?4, ?4, ?4)",
    )?
    .execute(params![kind, pack_id, payload.to_string(), now])?;
    Ok(conn.last_insert_rowid())
}

/// Queue reading all of a pack again, or leave it to one still waiting, which will see what changed: an Unreal pack
/// comes back from the editor in dozens of batches, each asking for this. One already running may have passed what
/// changed, and one for just some files (`assets`) isn't enough, so neither counts. `then_llm` holds if anyone asked.
pub(crate) fn enqueue_retag(conn: &Connection, pack_id: &str, then_llm: bool) -> Result<i64> {
    atomically(conn, "db::jobs::enqueue_retag", |c| retag_whole(c, pack_id, then_llm))
}

fn retag_whole(conn: &Connection, pack_id: &str, then_llm: bool) -> Result<i64> {
    let waiting = conn
        .prepare_cached(
            "UPDATE jobs SET payload = CASE WHEN ?3 THEN json_set(payload, '$.then_llm', json('true')) ELSE payload END
              WHERE id = (SELECT MIN(id) FROM jobs WHERE kind = ?1 AND pack_id = ?2 AND status = 'queued'
                             AND json_type(payload, '$.assets') IS NULL)
             RETURNING id",
        )?
        .query_row(params![crate::jobs::RETAG, pack_id, then_llm], |r| r.get(0))
        .optional()?;
    match waiting {
        Some(id) => Ok(id),
        None => enqueue(conn, crate::jobs::RETAG, Some(pack_id), &serde_json::json!({ "then_llm": then_llm })),
    }
}

/// Queue reading just these of a pack's files again. A read of the whole pack still waiting covers them, and they join
/// one of some files still waiting.
pub(crate) fn enqueue_retag_some(conn: &Connection, pack_id: &str, assets: &[String]) -> Result<i64> {
    atomically(conn, "db::jobs::enqueue_retag_some", |c| retag_some(c, pack_id, assets))
}

fn retag_some(conn: &Connection, pack_id: &str, assets: &[String]) -> Result<i64> {
    let ids = serde_json::json!(assets);
    let waiting = conn
        .prepare_cached(
            "UPDATE jobs SET payload = CASE WHEN json_type(payload, '$.assets') IS NULL THEN payload
                    ELSE json_set(payload, '$.assets', json((SELECT json_group_array(value) FROM
                           (SELECT value FROM json_each(jobs.payload, '$.assets') UNION SELECT value FROM json_each(?3)))))
                    END
              WHERE id = (SELECT id FROM jobs WHERE kind = ?1 AND pack_id = ?2 AND status = 'queued'
                           ORDER BY json_type(payload, '$.assets') IS NOT NULL, id LIMIT 1)
             RETURNING id",
        )?
        .query_row(params![crate::jobs::RETAG, pack_id, ids.to_string()], |r| r.get(0))
        .optional()?;
    match waiting {
        Some(id) => Ok(id),
        None => enqueue(
            conn,
            crate::jobs::RETAG,
            Some(pack_id),
            &serde_json::json!({ "assets": assets, "then_llm": false }),
        ),
    }
}

#[derive(Debug)]
pub(crate) struct JobRow {
    pub(crate) id: i64,
    pub(crate) kind: String,
    pub(crate) pack_id: Option<String>,
    pub(crate) payload: serde_json::Value,
    pub(crate) attempts: i64,
}

/// How soon a job runs, as SQL over the kind in `col`: 0 first. Work someone is waiting on (a pack being read, a
/// watched folder looked over, the library moved) comes before what was asked for (conversions, reading again), which
/// comes before what runs in the background (see [`crate::jobs::BACKGROUND`]); each in the order queued.
pub(crate) fn rank_sql(col: &str) -> String {
    let list = |kinds: &[&str]| kinds.iter().map(|k| format!("'{k}'")).collect::<Vec<_>>().join(", ");
    format!(
        "CASE WHEN {col} IN ({}) THEN 0 WHEN {col} IN ({}) THEN 2 ELSE 1 END",
        list(crate::jobs::URGENT),
        list(crate::jobs::BACKGROUND)
    )
}

/// The next job to run, most urgent first. Background jobs take at most `background_slots` workers between them, so
/// one left free can take anything more urgent that comes along. Tests' shorthand: the queue claims with
/// [`claim_job_limited`].
#[cfg(test)]
pub(crate) fn claim_job(conn: &Connection, background_slots: usize) -> Result<Option<JobRow>> {
    claim_job_limited(conn, background_slots, usize::MAX, false)
}

/// [`claim_job`], with at most `unreal_slots` Unreal conversions running at once: one takes far more memory and scratch
/// space than other jobs, so the worker count alone would let several run out the machine together. While Unreal Editor
/// is `exporting`, reading all of a pack waits until none of its files is left waiting for the editor: each batch that
/// comes back asks for it again, and one that started before the last batch would run once more for it.
pub(crate) fn claim_job_limited(
    conn: &Connection,
    background_slots: usize,
    unreal_slots: usize,
    exporting: bool,
) -> Result<Option<JobRow>> {
    let now = now();
    // Looked for first: an UPDATE waits its turn to write even when it finds nothing, and the workers ask often.
    let waiting: bool = conn
        .prepare_cached("SELECT EXISTS (SELECT 1 FROM jobs WHERE status = 'queued' AND run_after <= ?1)")?
        .query_row([&now], |r| r.get(0))?;
    if !waiting {
        return Ok(None);
    }
    // An upload going into a pack the library had already waits for whatever's working on that pack to finish, so
    // two jobs never add to one pack at once. Reading a pack again waits for the same going on already: the two would
    // share a scratch folder, and the first done would delete the other's files.
    let slots = i64::try_from(background_slots).unwrap_or(i64::MAX);
    let unreal = i64::try_from(unreal_slots).unwrap_or(i64::MAX);
    Ok(conn
        .prepare_cached(&CLAIM)?
        .query_row(params![&now, crate::jobs::INGEST, slots, crate::jobs::UNREAL, unreal, exporting], |r| {
            let payload: String = r.get(3)?;
            Ok(JobRow {
                id: r.get(0)?,
                kind: r.get(1)?,
                pack_id: r.get(2)?,
                payload: serde_json::from_str(&payload).unwrap_or_default(),
                attempts: r.get(4)?,
            })
        })
        .optional()?)
}

/// The UPDATE that claims a job for [`claim_job`]: `?1` now, `?2` the ingest kind, `?3` the background slots, `?4` the
/// Unreal conversion kind, `?5` its slots, `?6` whether Unreal Editor is exporting. A background job over the whole library (embedding pictures, say) waits
/// while the same one runs: each works through everything left, so two at once did the same work twice, and one was
/// queued behind each new pack's thumbnails until three ran at once. The one running looks again for what's left
/// before it ends, and the one waiting finds what came after.
///
/// A pack's materials wait until its see-through pictures are drawn again (see [`crate::see_through`]): spheres and
/// models are drawn in those thumbnails, and going first, as they're the more urgent, they wore the old ones.
static CLAIM: std::sync::LazyLock<String> = std::sync::LazyLock::new(|| {
    let background = crate::jobs::BACKGROUND.iter().map(|k| format!("'{k}'")).collect::<Vec<_>>().join(", ");
    format!(
        "UPDATE jobs SET status = 'running', attempts = attempts + 1, updated_at = ?1
         WHERE id = (SELECT q.id FROM jobs q WHERE q.status = 'queued' AND q.run_after <= ?1
                       AND NOT (q.kind = ?2 AND json_extract(q.payload, '$.from') IS NOT NULL
                                AND EXISTS (SELECT 1 FROM jobs r WHERE r.pack_id = q.pack_id AND r.status = 'running'))
                       AND NOT (q.kind = '{retag}' AND EXISTS (SELECT 1 FROM jobs r WHERE r.pack_id = q.pack_id
                                                                 AND r.kind = '{retag}' AND r.status = 'running'))
                       AND NOT (?6 AND q.kind = '{retag}' AND json_type(q.payload, '$.assets') IS NULL
                                AND EXISTS (SELECT 1 FROM assets a CROSS JOIN unreal_status u ON u.asset_id = a.id
                                             WHERE a.pack_id = q.pack_id AND u.status = 'needs_editor'))
                       AND NOT (q.kind = '{materials}' AND EXISTS (SELECT 1 FROM jobs r WHERE r.pack_id = q.pack_id
                                                                     AND r.kind = '{see_through}'
                                                                     AND r.status IN ('queued', 'running')))
                       AND NOT EXISTS (SELECT 1 FROM jobs replacement WHERE replacement.pack_id=q.pack_id AND replacement.id != q.id AND replacement.status IN ('queued','running') AND json_type(replacement.payload,'$.store_replace') IS NOT NULL AND q.kind != ?2)
                       AND NOT (q.pack_id IS NULL AND q.kind IN ({background})
                                AND EXISTS (SELECT 1 FROM jobs r WHERE r.kind = q.kind AND r.pack_id IS NULL
                                              AND r.payload = q.payload AND r.status = 'running'))
                       AND (q.kind NOT IN ({background})
                            OR (SELECT COUNT(*) FROM jobs r WHERE r.status = 'running' AND r.kind IN ({background})) < ?3)
                       AND (q.kind != ?4 OR (SELECT COUNT(*) FROM jobs r WHERE r.status = 'running' AND r.kind = ?4) < ?5)
                      ORDER BY {}, q.id LIMIT 1)
         RETURNING id, kind, pack_id, payload, attempts",
        rank_sql("q.kind"),
        retag = crate::jobs::RETAG,
        materials = crate::jobs::MATERIALS,
        see_through = crate::see_through::JOB
    )
});

pub(crate) fn finish_job(conn: &Connection, id: i64, error: Option<&str>, retry_in_secs: Option<i64>) -> Result<()> {
    let now = time::OffsetDateTime::now_utc();
    let fmt = |t: time::OffsetDateTime| t.format(&time::format_description::well_known::Rfc3339).unwrap_or_default();
    match (error, retry_in_secs) {
        (None, _) => conn
            .prepare_cached("UPDATE jobs SET status = 'done', error = NULL, updated_at = ?2 WHERE id = ?1")?
            .execute(params![id, fmt(now)])?,
        (Some(e), Some(secs)) => conn
            .prepare_cached(
                "UPDATE jobs SET status = 'queued', error = ?2, run_after = ?3, updated_at = ?4 WHERE id = ?1",
            )?
            .execute(params![id, e, fmt(now + time::Duration::seconds(secs)), fmt(now)])?,
        (Some(e), None) => conn
            .prepare_cached("UPDATE jobs SET status = 'failed', error = ?2, updated_at = ?3 WHERE id = ?1")?
            .execute(params![id, e, fmt(now)])?,
    };
    Ok(())
}

/// Packs left being read or tagged with no job left to finish them (`pack`, or every one) are ready: a job that failed
/// partway (an Unreal conversion, say) used to leave its pack "LLM is tagging" for good, with its menu grayed out.
/// What's done of it is usable, and it can be read or tagged again from there; `note` says why, when there's a reason.
/// A watched folder's scan reads its packs itself, so none is touched while a scan or a move is waiting or running.
pub(crate) fn settle_packs(conn: &Connection, pack: Option<&str>, note: Option<&str>) -> Result<usize> {
    let settled = conn.execute(
        "UPDATE packs SET status = 'ready', error = COALESCE(?2, error)
          WHERE status IN ('ingesting', 'analyzing') AND (?1 IS NULL OR id = ?1)
            AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = packs.id AND j.status IN ('queued', 'running'))
            AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.kind IN (?3, ?4) AND j.status IN ('queued', 'running'))",
        params![pack, note, crate::jobs::SCAN, crate::jobs::RELOCATE],
    )?;
    if pack.is_none() && settled > 0 {
        tracing::info!(packs = settled, "packs left unfinished by a job that stopped are ready as they are");
    }
    Ok(settled)
}

/// After a crash, anything left `running` gets another go.
pub(crate) fn requeue_stale_jobs(conn: &Connection) -> Result<usize> {
    Ok(conn.execute("UPDATE jobs SET status = 'queued' WHERE status = 'running'", [])?)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An upload going into a pack waits while another job works on that pack; other jobs carry on past it.
    #[test]
    fn an_upload_into_a_busy_pack_waits_its_turn() {
        let conn = crate::db::test_library();
        conn.execute_batch(
            "INSERT INTO packs (id, name, status, created_at) VALUES ('p', 'P', 'analyzing', 'x'), ('q', 'Q', 'ready', 'x');
             INSERT INTO jobs (kind, pack_id, payload, status, run_after, created_at, updated_at) VALUES
               ('llm_tag', 'p', '{}', 'running', '0', 'x', 'x'),
               ('ingest', 'p', '{\"from\":\"u\"}', 'queued', '0', 'x', 'x'),
               ('ingest', 'q', '{}', 'queued', '0', 'x', 'x');",
        )
        .unwrap();
        assert_eq!(claim_job(&conn, 1).unwrap().unwrap().pack_id.as_deref(), Some("q"));
        assert!(claim_job(&conn, 1).unwrap().is_none());
        conn.execute("UPDATE jobs SET status = 'done' WHERE pack_id = 'p' AND kind = 'llm_tag'", []).unwrap();
        let job = claim_job(&conn, 1).unwrap().unwrap();
        assert_eq!((job.kind.as_str(), job.pack_id.as_deref()), ("ingest", Some("p")));
    }

    /// Each batch back from Unreal Editor asks for its pack to be read again: one waiting does for them all, and it
    /// never runs beside another for the same pack.
    #[test]
    fn a_pack_is_read_again_once_at_a_time() {
        let conn = crate::db::test_library();
        let first = enqueue_retag(&conn, "p", false).unwrap();
        assert_eq!(enqueue_retag(&conn, "p", true).unwrap(), first);
        assert_eq!(enqueue_retag(&conn, "p", false).unwrap(), first);
        let job = claim_job(&conn, 1).unwrap().unwrap();
        assert_eq!((job.id, &job.payload["then_llm"]), (first, &serde_json::Value::Bool(true)));

        // What changes while it runs needs another, which waits for it. Another pack's doesn't wait.
        let some = enqueue(&conn, crate::jobs::RETAG, Some("p"), &serde_json::json!({ "assets": ["a"] })).unwrap();
        let second = enqueue_retag(&conn, "p", false).unwrap();
        assert!(second != first && second != some);
        let other = enqueue_retag(&conn, "q", false).unwrap();
        assert_eq!(claim_job(&conn, 1).unwrap().unwrap().id, other);
        assert!(claim_job(&conn, 1).unwrap().is_none());
        finish_job(&conn, first, None, None).unwrap();
        assert_eq!(claim_job(&conn, 1).unwrap().unwrap().id, some);
        assert!(claim_job(&conn, 1).unwrap().is_none());
        finish_job(&conn, some, None, None).unwrap();
        assert_eq!(claim_job(&conn, 1).unwrap().unwrap().id, second);
    }

    /// Models and spheres wear their maps' thumbnails, so those are drawn again first, though it's background work.
    #[test]
    fn a_packs_materials_wait_for_its_see_through_pictures() {
        let conn = crate::db::test_library();
        let add = |kind, pack| enqueue(&conn, kind, Some(pack), &serde_json::json!({})).unwrap();
        let next = || claim_job(&conn, 1).unwrap().map(|j| j.id);
        let pictures = add(crate::see_through::JOB, "p");
        let models = add(crate::jobs::MATERIALS, "p");
        let other = add(crate::jobs::MATERIALS, "q");
        assert_eq!(next(), Some(other), "another pack's don't wait");
        assert_eq!(next(), Some(pictures));
        assert_eq!(next(), None, "still being drawn");
        // Given up on, they're no longer waited for.
        finish_job(&conn, pictures, Some("no"), None).unwrap();
        assert_eq!(next(), Some(models));
    }

    /// Ten looks at what background work is left, held up together by a busy import, each found no sound job waiting
    /// and queued one.
    #[test]
    fn many_asking_at_once_queue_one_job() {
        const ASKING: usize = 6;
        type Ask<'a> = &'a (dyn Fn(&Connection, &str) -> Result<()> + Sync);
        let dir = tempfile::tempdir().unwrap();
        let pool = crate::db::open(&dir.path().join("hoard.db"), &dir.path().join("backups")).unwrap();
        let nothing = serde_json::json!({});
        let ask: [(&str, Ask); 4] = [
            (crate::jobs::SOUNDS, &|c, _| enqueue_once(c, crate::jobs::SOUNDS, None, &nothing).map(|_| ())),
            (crate::jobs::RELOCATE, &|c, _| {
                enqueue_unless_pending(c, crate::jobs::RELOCATE, None, &nothing).map(|_| ())
            }),
            (crate::jobs::RETAG, &|c, pack| enqueue_retag(c, pack, false).map(|_| ())),
            (crate::jobs::RETAG, &|c, pack| enqueue_retag_some(c, pack, &["a".to_owned()]).map(|_| ())),
        ];
        let conn = pool.get().unwrap();
        for (n, (kind, ask)) in ask.iter().enumerate() {
            for round in 0..5 {
                let pack = format!("{n}-{round}");
                conn.execute("DELETE FROM jobs", []).unwrap();
                let start = std::sync::Barrier::new(ASKING);
                std::thread::scope(|s| {
                    for _ in 0..ASKING {
                        s.spawn(|| {
                            let c = pool.get().unwrap();
                            start.wait();
                            ask(&c, &pack).unwrap();
                        });
                    }
                });
                let queued: i64 =
                    conn.query_row("SELECT COUNT(*) FROM jobs WHERE kind = ?1", [kind], |r| r.get(0)).unwrap();
                assert_eq!(queued, 1, "{kind}, round {round}");
            }
        }
    }

    #[test]
    fn files_to_read_again_join_what_is_waiting() {
        let conn = crate::db::test_library();
        let ids = |list: &[&str]| list.iter().map(|s| (*s).to_owned()).collect::<Vec<_>>();
        let some = enqueue_retag_some(&conn, "p", &ids(&["a", "b"])).unwrap();
        assert_eq!(enqueue_retag_some(&conn, "p", &ids(&["b", "c"])).unwrap(), some);
        let job = claim_job(&conn, 1).unwrap().unwrap();
        assert_eq!(job.payload, serde_json::json!({ "assets": ["a", "b", "c"], "then_llm": false }));
        // One running doesn't take more, and one of the whole pack needs no list.
        let whole = enqueue_retag(&conn, "p", false).unwrap();
        assert_ne!(whole, some);
        assert_eq!(enqueue_retag_some(&conn, "p", &ids(&["d"])).unwrap(), whole);
        finish_job(&conn, some, None, None).unwrap();
        assert_eq!(claim_job(&conn, 1).unwrap().unwrap().payload, serde_json::json!({ "then_llm": false }));
    }

    /// An upload queued behind a library's worth of AI tagging runs first, and the tagging never takes the last
    /// worker while something more urgent could want it.
    #[test]
    fn urgent_work_goes_before_background_work() {
        let conn = crate::db::test_library();
        conn.execute_batch(
            "INSERT INTO jobs (kind, pack_id, payload, status, run_after, created_at, updated_at) VALUES
               ('llm_tag', 'a', '{}', 'queued', '0', 'x', 'x'),
               ('embed', NULL, '{}', 'queued', '0', 'x', 'x'),
               ('convert', 'b', '{}', 'queued', '0', 'x', 'x'),
               ('ingest', 'c', '{}', 'queued', '0', 'x', 'x');",
        )
        .unwrap();
        let next = |slots| claim_job(&conn, slots).unwrap().map(|j| j.kind);
        assert_eq!(next(1).as_deref(), Some("ingest"));
        assert_eq!(next(1).as_deref(), Some("convert"));
        assert_eq!(next(1).as_deref(), Some("llm_tag"));
        // One background job is running and that's all it may have.
        assert_eq!(next(1), None);
        assert_eq!(next(2).as_deref(), Some("embed"));
    }

    /// A job over the whole library waits while the same one runs; one for a pack, or a different one, doesn't.
    #[test]
    fn a_library_wide_job_waits_for_the_same_one_running() {
        let conn = crate::db::test_library();
        conn.execute_batch(
            "INSERT INTO jobs (kind, pack_id, payload, status, run_after, created_at, updated_at) VALUES
               ('embed', NULL, '{}', 'running', '0', 'x', 'x'),
               ('embed', NULL, '{}', 'queued', '0', 'x', 'x'),
               ('looks', NULL, '{}', 'queued', '0', 'x', 'x'),
               ('llm_tag', 'a', '{}', 'running', '0', 'x', 'x'),
               ('llm_tag', 'b', '{}', 'queued', '0', 'x', 'x');",
        )
        .unwrap();
        let next = || claim_job(&conn, 8).unwrap().map(|j| j.kind);
        let mut started = vec![next().unwrap(), next().unwrap()];
        started.sort();
        assert_eq!(started, ["llm_tag", "looks"]);
        assert_eq!(next(), None, "the second embedding job waits");
        conn.execute("UPDATE jobs SET status = 'done' WHERE id = 1", []).unwrap();
        assert_eq!(next().as_deref(), Some("embed"));
    }

    /// However many workers there are, Unreal conversions take only their own few, and the rest go on with other work.
    #[test]
    fn unreal_conversions_have_their_own_limit() {
        let conn = crate::db::test_library();
        conn.execute_batch(
            "INSERT INTO jobs (kind, pack_id, payload, status, run_after, created_at, updated_at) VALUES
               ('unreal_convert', 'a', '{}', 'queued', '0', 'x', 'x'),
               ('unreal_convert', 'b', '{}', 'queued', '0', 'x', 'x'),
               ('convert', 'c', '{}', 'queued', '0', 'x', 'x');",
        )
        .unwrap();
        let next = |unreal| claim_job_limited(&conn, 8, unreal, false).unwrap().map(|j| j.kind);
        assert_eq!(next(1).as_deref(), Some("unreal_convert"));
        assert_eq!(next(1).as_deref(), Some("convert"), "the second conversion waits for the first");
        assert_eq!(next(1), None);
        assert_eq!(next(2).as_deref(), Some("unreal_convert"));
    }

    /// While Unreal Editor exports a pack's files, reading all of that pack waits for the last of them: it's asked for
    /// again as each batch comes back. Reading some of its files, another pack, or any pack once the editor stops,
    /// doesn't wait.
    #[test]
    fn reading_a_whole_pack_waits_for_its_files_from_the_editor() {
        let conn = crate::db::test_library();
        conn.execute_batch(
            "INSERT INTO packs (id, name, status, created_at) VALUES ('p', 'P', 'ready', 'x'), ('q', 'Q', 'ready', 'x');
             INSERT INTO blobs (hash, size, created_at) VALUES ('h', 1, 'x');
             INSERT INTO assets (id, pack_id, blob_hash, path, name, ext, kind, created_at, updated_at) VALUES
               ('a', 'p', 'h', 'SM_A.uasset', 'SM_A', 'uasset', 'model', 'x', 'x');
             INSERT INTO unreal_status (asset_id, status, updated_at) VALUES ('a', 'needs_editor', 'x');
             INSERT INTO jobs (kind, pack_id, payload, status, run_after, created_at, updated_at) VALUES
               ('retag', 'p', '{}', 'queued', '0', 'x', 'x'),
               ('retag', 'p', '{\"assets\":[\"a\"]}', 'queued', '0', 'x', 'x'),
               ('retag', 'q', '{}', 'queued', '0', 'x', 'x');",
        )
        .unwrap();
        let next = |exporting| {
            claim_job_limited(&conn, 8, usize::MAX, exporting).unwrap().map(|j| (j.pack_id.unwrap(), j.payload))
        };
        let (pack, payload) = next(true).unwrap();
        assert_eq!((pack.as_str(), payload["assets"].is_array()), ("p", true), "some of its files don't wait");
        conn.execute("UPDATE jobs SET status = 'done' WHERE status = 'running'", []).unwrap();
        assert_eq!(next(true).unwrap().0, "q", "another pack doesn't wait");
        conn.execute("UPDATE jobs SET status = 'done' WHERE status = 'running'", []).unwrap();
        assert!(next(true).is_none(), "all of p waits while its file is exported");
        conn.execute("UPDATE unreal_status SET status = 'failed'", []).unwrap();
        assert_eq!(next(true).unwrap().0, "p", "and goes once none is left waiting");
        conn.execute("UPDATE jobs SET status = 'queued' WHERE status = 'running'", []).unwrap();
        conn.execute("UPDATE unreal_status SET status = 'needs_editor'", []).unwrap();
        assert_eq!(next(false).unwrap().0, "p", "or once the editor isn't exporting");
    }

    #[test]
    fn a_pack_with_no_job_left_to_finish_it_is_ready() {
        let conn = crate::db::test_library();
        conn.execute_batch(
            "INSERT INTO packs (id, name, status, created_at) VALUES
               ('stuck', 'Stuck', 'analyzing', 'x'), ('reading', 'Reading', 'ingesting', 'x'),
               ('tagging', 'Tagging', 'analyzing', 'x'), ('done', 'Done', 'ready', 'x'),
               ('broken', 'Broken', 'failed', 'x'), ('sent', 'Sent', 'uploading', 'x');
             INSERT INTO jobs (kind, pack_id, payload, status, run_after, created_at, updated_at) VALUES
               ('unreal', 'stuck', '{}', 'failed', 'x', 'x', 'x'),
               ('ingest', 'reading', '{}', 'running', 'x', 'x', 'x'),
               ('llm_tag', 'tagging', '{}', 'queued', 'x', 'x', 'x');",
        )
        .unwrap();
        let status = |id: &str| -> (String, Option<String>) {
            conn.query_row("SELECT status, error FROM packs WHERE id = ?1", [id], |r| Ok((r.get(0)?, r.get(1)?)))
                .unwrap()
        };
        // Only its own pack, after a job.
        assert_eq!(settle_packs(&conn, Some("done"), Some("no")).unwrap(), 0);
        assert_eq!(settle_packs(&conn, Some("stuck"), Some("unreal stopped: bad package")).unwrap(), 1);
        assert_eq!(status("stuck"), ("ready".into(), Some("unreal stopped: bad package".into())));
        // Every pack, at start: those with a job waiting or running, and those not being read, are left as they are.
        conn.execute("UPDATE packs SET status = 'analyzing', error = NULL WHERE id = 'stuck'", []).unwrap();
        // Not while a watched folder's scan may be reading packs of its own.
        conn.execute(
            "INSERT INTO jobs (kind, payload, status, run_after, created_at, updated_at)
             VALUES (?1, '{}', 'queued', 'x', 'x', 'x')",
            [crate::jobs::SCAN],
        )
        .unwrap();
        assert_eq!(settle_packs(&conn, None, None).unwrap(), 0);
        conn.execute("UPDATE jobs SET status = 'done' WHERE kind = ?1", [crate::jobs::SCAN]).unwrap();
        assert_eq!(settle_packs(&conn, None, None).unwrap(), 1);
        assert_eq!(status("stuck"), ("ready".into(), None));
        for (id, want) in
            [("reading", "ingesting"), ("tagging", "analyzing"), ("broken", "failed"), ("sent", "uploading")]
        {
            assert_eq!(status(id).0, want, "{id}");
        }
    }
}
