//! See-through pictures' thumbnails drawn again, one pack at a time in the background. Their thumbnails were once
//! scaled down unweighted by how solid each pixel is, so the color clear pixels hold (black, mostly) ran into the
//! solid ones beside them: thin cut-out shapes, a blade of grass or a hair card, came out nearly black. Each is
//! analyzed again as an import would, and marked `thumb_weighted` whether or not its thumbnail changed, so a job
//! stopped partway takes up where it left off.

use anyhow::Result;
use rusqlite::{OptionalExtension as _, params};

use crate::AppState;
use crate::db;

/// The job: redraw one pack's see-through pictures (see the module's notes).
pub(crate) const JOB: &str = "redraw_see_through";

pub(crate) async fn run_job(state: &AppState, pack_id: &str) -> Result<()> {
    let pack = pack_id.to_owned();
    let todo: Vec<(String, String, String, String)> = db::call(&state.pool, move |c| {
        Ok(c.prepare(
            "SELECT id, path, ext, blob_hash FROM assets
              WHERE pack_id = ?1 AND kind = 'texture' AND json_extract(meta, '$.alpha') = 1
                AND json_type(meta, '$.thumb_weighted') IS NULL AND thumb_source IS NULL
              ORDER BY path",
        )?
        .query_map([&pack], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
        .collect::<rusqlite::Result<_>>()?)
    })
    .await?;
    let (total, mut redrawn) = (todo.len(), 0usize);
    for (done, (id, path, ext, hash)) in todo.into_iter().enumerate() {
        crate::activity::job_progress(JOB, Some(pack_id), done, total, "pictures");
        let thumb = match drawn(state, &path, &ext, &hash).await {
            Ok(t) => t,
            Err(e) => {
                tracing::debug!(asset = %id, error = %format!("{e:#}"), "see-through picture not drawn again");
                None
            }
        };
        let stored = match thumb {
            Some(t) => Some(state.blobs.put_cache_bytes(t).await?),
            None => None,
        };
        let old = db::call(&state.pool, move |c| put(c, &id, stored.as_ref())).await?;
        if let Some(old) = old {
            redrawn += 1;
            crate::jobs::delete_unused(state, vec![old]).await.ok();
        }
    }
    tracing::info!(pack = pack_id, redrawn, of = total, "see-through pictures drawn again");
    Ok(())
}

/// A picture's thumbnail as an import draws it now, from a copy of its file; `None` when it has none.
async fn drawn(state: &AppState, path: &str, ext: &str, hash: &str) -> Result<Option<Vec<u8>>> {
    std::fs::create_dir_all(state.cfg.tmp_dir())?;
    let work = tempfile::Builder::new().prefix("see-through-").tempdir_in(state.cfg.tmp_dir())?;
    let name = path.rsplit('/').next().filter(|n| !n.is_empty() && !n.contains(['\\', ':'])).unwrap_or("picture");
    let file = work.path().join(name);
    state.blobs.download_to(hash, &file).await?;
    let ext = ext.to_owned();
    let a = crate::heavy::run("see_through", move || {
        let a = crate::analyze::analyze(&file, work.path(), hoard_core::AssetKind::Texture, &ext);
        drop(work);
        a
    })
    .await?;
    Ok(a.thumb)
}

/// Mark `id` done, with `stored` as its thumbnail when there is one; the old thumbnail (hash, size) when it changed.
fn put(c: &rusqlite::Connection, id: &str, stored: Option<&crate::blobs::StoredBlob>) -> Result<Option<(String, i64)>> {
    let tx = db::transaction(c, "see_through::put")?;
    let mut old = None;
    if let Some(s) = stored {
        let size = i64::try_from(s.size).unwrap_or(i64::MAX);
        tx.execute(
            "INSERT INTO blobs (hash, size, created_at) VALUES (?1, ?2, ?3) ON CONFLICT (hash) DO NOTHING",
            params![s.hash, size, db::now()],
        )?;
        let before: Option<String> = tx
            .query_row("SELECT thumb_hash FROM assets WHERE id = ?1 AND thumb_source IS NULL", [id], |r| r.get(0))
            .optional()?
            .flatten();
        if before.as_deref().is_some_and(|b| b != s.hash) {
            tx.execute("UPDATE assets SET thumb_hash = ?2 WHERE id = ?1", params![id, s.hash])?;
            let b = before.unwrap_or_default();
            let size: Option<i64> =
                tx.query_row("SELECT size FROM blobs WHERE hash = ?1", [&b], |r| r.get(0)).optional()?;
            old = size.map(|size| (b, size));
        }
    }
    tx.execute("UPDATE assets SET meta = json_set(meta, '$.thumb_weighted', 1) WHERE id = ?1", [id])?;
    tx.commit()?;
    Ok(old)
}
