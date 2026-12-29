//! Optional conversion of authoring formats to GLB with headless Blender.
//!
//! Hoard reads most model formats itself (polysmelt, see `meshes`), but not .blend or Alembic, which Blender imports
//! and exports with its glTF exporter. So for those formats Hoard materializes the asset plus its linked files
//! (so textures resolve) in a temp folder, runs `blender -b` with a tiny export script, and stores the GLB
//! as a *derivative* of the original. The derivative feeds the thumbnail renderer and the browser preview,
//! and is downloadable for engines that want glTF. The original is never touched.

use std::time::Duration;

use anyhow::{Context, Result, bail};
use rusqlite::{Connection, params};

use crate::{AppState, analyze, db, issues, jobs};

/// Extensions worth sending through Blender: the model formats Hoard can't read itself. FBX isn't one: Blender's
/// importer turns a texture with an alpha channel into a see-through material even when the FBX says not to use it.
/// Collada and X3D aren't either, since polysmelt reads them; those Blender converted before keep their GLB.
pub(crate) const CONVERTIBLE: &[&str] = &["blend", "abc"];
const TIMEOUT: Duration = Duration::from_secs(180);

/// Blender-side script: import by extension, export everything as one GLB. A step that fails says why on one
/// line starting `HOARD-ERROR `, which is what the server records: Blender's own last words on a failed script are
/// the whole script echoed back.
const EXPORT_SCRIPT: &str = r#"
import os, sys, bpy
src, dst = sys.argv[sys.argv.index("--") + 1:][:2]
ext = src.rsplit(".", 1)[-1].lower()
name = os.path.basename(src)

def fail(what, why):
    why = str(why).replace(src, name).replace(src.replace("\\", "/"), name)
    why = " ".join(why.split())
    if why.startswith("Error: "):
        why = why[len("Error: "):]
    sys.stderr.write("HOARD-ERROR " + what + ": " + why + "\n")
    sys.stderr.flush()
    raise SystemExit(1)

def run(what, op):
    try:
        result = op()
    except Exception as e:
        if "could not be found" in str(e):
            fail(what, "this Blender has no importer for ." + ext + " files")
        fail(what, e)
    if "FINISHED" not in result:
        fail(what, "Blender stopped without saying why")

if ext == "blend":
    run("couldn't open it", lambda: bpy.ops.wm.open_mainfile(filepath=src))
else:
    bpy.ops.wm.read_factory_settings(use_empty=True)
    importers = {
        "abc": lambda: bpy.ops.wm.alembic_import(filepath=src),
    }
    run("couldn't import it", importers[ext])
run("couldn't export a GLB",
    lambda: bpy.ops.export_scene.gltf(filepath=dst, export_format="GLB", export_animations=True, export_apply=True))
"#;

/// Why a conversion failed, from what Blender wrote to stderr: the script's `HOARD-ERROR` line, or else (a crash,
/// or Blender failing to start) its last few lines, leaving out the script it echoes back.
fn blender_error(stderr: &str) -> String {
    if let Some(why) = stderr.lines().rev().find_map(|l| l.strip_prefix("HOARD-ERROR ")) {
        return why.trim().to_owned();
    }
    let mut lines = Vec::new();
    let mut echo = false;
    for l in stderr.lines() {
        if l.starts_with("Error: script failed, expr:") {
            echo = !l.trim_end().ends_with("exiting.");
        } else if echo {
            echo = !l.trim_end().ends_with("', exiting.");
        } else if !l.trim().is_empty() {
            lines.push(l.trim());
        }
    }
    lines[lines.len().saturating_sub(3)..].join(" | ")
}

/// Find or fetch Blender for the current setting. When it becomes ready because the setting was just changed
/// (`changed`) or because it was just downloaded, packs that were ingested without it get their conversions queued.
/// A plain restart doesn't: those packs were either converted already or failed for reasons a rerun won't fix.
pub(crate) fn start_blender(state: &AppState, changed: bool) {
    let st = std::sync::Arc::clone(state);
    let setting = state.settings.get().blender.clone();
    crate::blender::start(
        &setting,
        state.cfg.tools_dir(),
        crate::tools::editor_downloads(&state.cfg),
        move |downloaded| {
            if !(changed || downloaded) {
                return;
            }
            tokio::spawn(async move {
                match db::call(&st.pool, |c| backfill(c)).await {
                    Ok(0) => {}
                    Ok(n) => {
                        tracing::info!(packs = n, "queued Blender conversions for packs that waited for it");
                        st.wake.notify_one();
                    }
                    Err(e) => tracing::warn!(error = %format!("{e:#}"), "could not queue Blender conversions"),
                }
            });
        },
    );
}

/// Queue a conversion for every ready pack with a convertible file that has no GLB yet and no conversion pending.
fn backfill(conn: &Connection) -> Result<usize> {
    let placeholders = vec!["?"; CONVERTIBLE.len()].join(",");
    let args: Vec<&dyn rusqlite::ToSql> = CONVERTIBLE.iter().map(|e| e as &dyn rusqlite::ToSql).collect();
    let packs: Vec<String> = conn
        .prepare(&format!(
            "SELECT DISTINCT a.pack_id FROM assets a JOIN packs p ON p.id = a.pack_id
              WHERE p.status = 'ready' AND a.ext IN ({placeholders})
                AND NOT EXISTS (SELECT 1 FROM derivatives d WHERE d.asset_id = a.id AND d.kind = 'glb')
                AND NOT EXISTS (SELECT 1 FROM jobs j WHERE j.pack_id = a.pack_id AND j.kind = '{kind}'
                                  AND j.status IN ('queued', 'running'))",
            kind = jobs::CONVERT,
        ))?
        .query_map(args.as_slice(), |r| r.get(0))?
        .collect::<rusqlite::Result<_>>()?;
    let mut queued = 0;
    for p in &packs {
        queued += usize::from(db::enqueue_unless_pending(conn, jobs::CONVERT, Some(p), &serde_json::json!({}))?);
    }
    Ok(queued)
}

/// After ingest: queue a conversion job if Blender is ready and the pack has convertible files.
pub(crate) fn maybe_enqueue(state: &AppState, conn: &Connection, pack_id: &str) -> Result<()> {
    if crate::blender::tool().is_none() {
        return Ok(());
    }
    let placeholders = vec!["?"; CONVERTIBLE.len()].join(",");
    let mut args: Vec<&dyn rusqlite::ToSql> = vec![&pack_id];
    args.extend(CONVERTIBLE.iter().map(|e| e as &dyn rusqlite::ToSql));
    let n: i64 = conn.query_row(
        &format!("SELECT COUNT(*) FROM assets WHERE pack_id = ? AND ext IN ({placeholders})"),
        args.as_slice(),
        |r| r.get(0),
    )?;
    if n > 0 && db::enqueue_once(conn, jobs::CONVERT, Some(pack_id), &serde_json::json!({}))? {
        state.wake.notify_one();
    }
    Ok(())
}

struct Todo {
    id: String,
    path: String,
    has_thumb: bool,
    deps: Vec<db::BundleFile>,
}

pub(crate) async fn convert_pack(state: &AppState, pack_id: &str) -> Result<()> {
    let blender = crate::blender::tool().context("Blender isn't available; turn it on in Settings")?;
    let pid = pack_id.to_owned();
    let todo: Vec<Todo> = db::call(&state.pool, move |c| {
        let mut stmt = c.prepare(
            "SELECT id, path, ext, thumb_hash IS NOT NULL FROM assets a WHERE pack_id = ?1
               AND NOT EXISTS (SELECT 1 FROM derivatives d WHERE d.asset_id = a.id AND d.kind = 'glb')",
        )?;
        let rows: Vec<(String, String, String, bool)> = stmt
            .query_map([&pid], |r| Ok((r.get(0)?, r.get(1)?, r.get(2)?, r.get(3)?)))?
            .collect::<rusqlite::Result<_>>()?;
        let mut todo = Vec::new();
        for (id, path, ext, has_thumb) in rows {
            if CONVERTIBLE.contains(&ext.as_str()) {
                let ids = db::dependency_closure(c, &id, false)?;
                todo.push(Todo { deps: db::bundle_files(c, &ids)?, id, path, has_thumb });
            }
        }
        Ok(todo)
    })
    .await?;

    let mut failures = Vec::new();
    for (n, t) in todo.iter().enumerate() {
        crate::activity::job_progress(jobs::CONVERT, Some(pack_id), n, todo.len(), "models");
        if let Err(e) = convert_one(state, &blender, t).await {
            tracing::warn!(asset = %t.path, error = %format!("{e:#}"), "Blender conversion failed");
            failures.push((t.path.clone(), format!("{e:#}")));
        }
    }
    let (pid, n_failed, st) = (pack_id.to_owned(), failures.len(), std::sync::Arc::clone(state));
    db::call(&state.pool, move |c| {
        issues::clear(c, &[issues::CONVERT], issues::At::pack(&pid));
        for (path, why) in &failures {
            issues::note(c, issues::CONVERT, issues::At::file(&pid, path), why);
        }
        // What was converted may be a clip (`run.blend`) or a character clips play on.
        crate::animations::sort_pack(c, &pid)?;
        // A conversion rule may take what Blender made, once the pack's been read (adding it does this itself).
        let status: String = c.query_row("SELECT status FROM packs WHERE id = ?1", [&pid], |r| r.get(0))?;
        if status != hoard_core::PackStatus::Ingesting.as_str() {
            crate::reformat::maybe_enqueue(&st, c, &pid, crate::reformat::Request::default())?;
        }
        Ok(())
    })
    .await?;
    // A .blend of many pieces has them once it's a GLB, and of many clips its takes.
    crate::pieces::make_logged(state, pack_id).await;
    if crate::takes::make(state, pack_id).await.unwrap_or_else(|e| {
        tracing::warn!(pack = pack_id, error = %format!("{e:#}"), "couldn't make the pack's takes");
        false
    }) {
        crate::motion::kick(state);
    }
    let failures = n_failed;
    tracing::info!(pack = pack_id, converted = todo.len() - failures, failures, "conversion finished");
    Ok(())
}

/// A thumbnail drawn from a converted model.
fn draw_thumb(glb: &[u8]) -> Option<Vec<u8>> {
    let img = analyze::renderer()?.render_slice(glb, 256).ok()?;
    analyze::thumb_bytes(&img, false).ok()
}

/// Thumbnails for a pack's models that have none but were converted already: a .blend with no preview of its own,
/// once its analysis has run again. Runs on a blocking thread.
pub(crate) fn thumbs_from_conversions(state: &AppState, rt: &tokio::runtime::Handle, pack_id: &str) -> Result<()> {
    let todo: Vec<(String, String)> = state
        .pool
        .get()?
        .prepare(
            "SELECT a.id, d.blob_hash FROM assets a JOIN derivatives d ON d.asset_id = a.id AND d.kind = 'glb'
             WHERE a.pack_id = ?1 AND a.thumb_hash IS NULL",
        )?
        .query_map([pack_id], |r| Ok((r.get(0)?, r.get(1)?)))?
        .collect::<rusqlite::Result<_>>()?;
    for (id, glb) in todo {
        let Some(thumb) = draw_thumb(&rt.block_on(state.blobs.read_all(&glb))?) else { continue };
        let blob = rt.block_on(state.blobs.put_cache_bytes(thumb))?;
        let conn = state.pool.get()?;
        conn.prepare_cached("INSERT INTO blobs (hash, size, created_at) VALUES (?1, ?2, ?3) ON CONFLICT DO NOTHING")?
            .execute(params![blob.hash, blob.size as i64, db::now()])?;
        conn.prepare_cached("UPDATE assets SET thumb_hash = ?2 WHERE id = ?1 AND thumb_hash IS NULL")?
            .execute(params![id, blob.hash])?;
    }
    Ok(())
}

async fn convert_one(state: &AppState, blender: &crate::blender::Tool, t: &Todo) -> Result<()> {
    let scratch = state.cfg.scratch(&format!("convert-{}-", t.id))?;
    let work = scratch.path().to_owned();
    let result = async {
        // Recreate the files' original layout so relative texture paths resolve inside Blender.
        for f in &t.deps {
            let dest = work.join(&f.path);
            if let Some(parent) = dest.parent() {
                tokio::fs::create_dir_all(parent).await?;
            }
            state.blobs.download_to(&f.hash, &dest).await?;
        }
        let src = work.join(&t.path);
        let out = work.join("__hoard_out.glb");
        let mut cmd = crate::heavy::command(&blender.path);
        cmd.arg("-b")
            .arg("--factory-startup")
            .arg("--python-exit-code")
            .arg("1")
            .arg("--python-expr")
            .arg(EXPORT_SCRIPT)
            .arg("--")
            .arg(&src)
            .arg(&out)
            // What it prints as it goes isn't read; only what it says went wrong is.
            .stdout(std::process::Stdio::null())
            .kill_on_drop(true);
        let version = &blender.version;
        let output = tokio::time::timeout(TIMEOUT, cmd.output())
            .await
            .with_context(|| format!("{version} took more than {} minutes", TIMEOUT.as_secs() / 60))??;
        let stderr = String::from_utf8_lossy(&output.stderr);
        tracing::debug!(asset = %t.path, status = %output.status, %stderr, "Blender's output");
        if !output.status.success() {
            bail!("{version} {}", blender_error(&stderr));
        }
        if !out.is_file() {
            bail!("{version} finished without writing a GLB");
        }
        let glb = tokio::fs::read(&out).await?;
        let rig = crate::animations::rig_of_glb(&glb);

        // Thumbnail from the converted model, if the original had none.
        let thumb = if t.has_thumb {
            None
        } else {
            let bytes = glb.clone();
            crate::heavy::run("thumbnail", move || draw_thumb(&bytes)).await?
        };
        let glb_blob = state.blobs.put_bytes(glb, hoard_core::AssetKind::Model).await?;
        let thumb_blob = match thumb {
            Some(bytes) => Some(state.blobs.put_cache_bytes(bytes).await?),
            None => None,
        };
        let id = t.id.clone();
        db::call(&state.pool, move |c| {
            let now = db::now();
            let tx = db::transaction(c, "convert::convert_one")?;
            for b in std::iter::once(&glb_blob).chain(thumb_blob.as_ref()) {
                tx.prepare_cached(
                    "INSERT INTO blobs (hash, size, created_at) VALUES (?1, ?2, ?3) ON CONFLICT DO NOTHING",
                )?
                .execute(params![b.hash, b.size as i64, now])?;
            }
            tx.execute(
                "INSERT INTO derivatives (asset_id, kind, blob_hash, created_at) VALUES (?1, 'glb', ?2, ?3)
                 ON CONFLICT (asset_id, kind) DO UPDATE SET blob_hash = excluded.blob_hash",
                params![id, glb_blob.hash, now],
            )?;
            if let Some(tb) = &thumb_blob {
                tx.execute(
                    "UPDATE assets SET thumb_hash = ?2 WHERE id = ?1 AND thumb_hash IS NULL",
                    params![id, tb.hash],
                )?;
            }
            crate::animations::store(&tx, &id, rig.as_ref())?;
            tx.commit()?;
            Ok(())
        })
        .await
    }
    .await;
    drop(scratch);
    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn blender_errors_are_the_marked_line_or_its_last_words() {
        let marked = "Read prefs\nTraceback (most recent call last):\n  File x\nHOARD-ERROR couldn't import it: no \
                      geometry in 'a.dae'\nError: script failed, expr: '\nimport os\n', exiting.\n";
        assert_eq!(blender_error(marked), "couldn't import it: no geometry in 'a.dae'");
        let crashed = "Read prefs\nWriting: C:\\tmp\\blender.crash.txt\nSegmentation fault\n\
                       Error: script failed, expr: '\nimport os, sys\nrun(1)\n', exiting.\n";
        assert_eq!(blender_error(crashed), "Read prefs | Writing: C:\\tmp\\blender.crash.txt | Segmentation fault");
    }
}
