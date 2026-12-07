//! What work cut short leaves behind, put right when the server starts, before any work is handed out: maintenance
//! runs the stop interrupted, the scratch folders of Unreal conversions that a crash or a stop left, the caches
//! Hoard's own Unreal Editor kept between runs before each run got its own, and work that failed only because the
//! disk or memory ran out.

use std::path::{Path, PathBuf};

use crate::config::Config;

/// Put right what work cut short left behind. Before the workers start, so no run's scratch is taken for a leftover
/// and what's queued again is handed out with the rest.
pub(crate) async fn put_right(state: &crate::AppState) -> anyhow::Result<()> {
    crate::maintenance::mark_interrupted(&*state.pool.get()?)?;
    clear_unreal_scratch(&state.cfg);
    retry_what_ran_out(state).await;
    Ok(())
}

/// Clear the Unreal scratch no run is using and, for Hoard's own editor, what it cached between runs. What goes is
/// listed now, before any work is handed out, so a run that starts later keeps its own; the removing, which can take
/// a while for a cache that grew for months, happens on a thread of its own.
fn clear_unreal_scratch(cfg: &Config) {
    let mut scratch = Vec::new();
    // The managed worker's scratch, with the throwaway projects inside it, and native conversion's.
    for (dir, prefix) in [(cfg.tools_dir(), "unreal-worker-"), (cfg.tmp_dir(), "unreal-")] {
        let Ok(entries) = std::fs::read_dir(&dir) else { continue };
        for e in entries.flatten() {
            if e.file_name().to_string_lossy().starts_with(prefix) && e.file_type().is_ok_and(|t| t.is_dir()) {
                scratch.push(e.path());
            }
        }
    }
    // Each run keeps its caches in its own scratch now, so the ones these held aren't written again.
    let editor = crate::tools::editor_downloads(cfg)
        .then(|| (cfg.tools_dir().join("unreal"), std::env::var_os("HOME").map(PathBuf::from)));
    if scratch.is_empty() && editor.is_none() {
        return;
    }
    std::thread::spawn(move || {
        let mut freed: u64 = scratch.iter().map(|d| remove(d)).sum();
        if let Some((engine, home)) = editor {
            freed += clear_editor_caches(&engine, home);
        }
        if freed > 0 {
            tracing::info!(mb = freed >> 20, "cleared what Unreal conversions left behind");
        }
    });
}

/// Start again the work that failed only because the disk or memory ran out (see [`crate::issues::retry_what_ran_out`]).
async fn retry_what_ran_out(state: &crate::AppState) {
    let st = std::sync::Arc::clone(state);
    match crate::db::call(&state.pool, move |c| crate::issues::retry_what_ran_out(c, &st)).await {
        Ok(0) => {}
        Ok(n) => tracing::info!(n, "work that failed for want of disk or memory started again"),
        Err(e) => tracing::warn!(error = %format!("{e:#}"), "could not start again work that failed for want of room"),
    }
}

/// The caches the editor Hoard installed kept in its user folder and its own folders: its derived data cache, Unreal
/// Zen's store, saved logs and settings. Each run now keeps these in its throwaway project, so they only ever grew
/// before that. The engine's shipped cache files (`.ddp`) stay.
fn clear_editor_caches(engine: &Path, home: Option<PathBuf>) -> u64 {
    let mut freed = 0;
    let ddc = engine.join("Engine/DerivedDataCache");
    if let Ok(entries) = std::fs::read_dir(&ddc) {
        for e in entries.flatten() {
            if e.file_type().is_ok_and(|t| t.is_dir()) {
                freed += remove(&e.path());
            }
        }
    }
    let mut whole = vec![engine.join("Engine/Saved")];
    if let Some(home) = home {
        // Where Unreal on Linux keeps its user folder; the container's HOME is Hoard's.
        whole.push(home.join(".config/Epic/UnrealEngine"));
    }
    for dir in whole {
        if dir.is_dir() {
            freed += remove(&dir);
        }
    }
    freed
}

/// Remove a folder, returning its size if it went.
fn remove(dir: &Path) -> u64 {
    let size = crate::maintenance::dir_size(dir);
    match std::fs::remove_dir_all(dir) {
        Ok(()) => size,
        Err(error) => {
            tracing::warn!(path = %dir.display(), %error, "could not clear Unreal leftovers");
            0
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn editor_caches_go_but_shipped_ones_stay() {
        let dir = tempfile::tempdir().unwrap();
        let engine = dir.path().join("unreal");
        let home = dir.path().join("home");
        let ddc = engine.join("Engine/DerivedDataCache");
        std::fs::create_dir_all(ddc.join("0/1")).unwrap();
        std::fs::write(ddc.join("0/1/x.udd"), [0u8; 100]).unwrap();
        std::fs::write(ddc.join("Compressed.ddp"), [0u8; 10]).unwrap();
        std::fs::create_dir_all(engine.join("Engine/Saved/Logs")).unwrap();
        std::fs::write(engine.join("Engine/Saved/Logs/a.log"), [0u8; 5]).unwrap();
        let zen = home.join(".config/Epic/UnrealEngine/Common/Zen/Data");
        std::fs::create_dir_all(&zen).unwrap();
        std::fs::write(zen.join("cas"), [0u8; 50]).unwrap();
        std::fs::create_dir_all(engine.join("Engine/Binaries")).unwrap();

        assert_eq!(clear_editor_caches(&engine, Some(home.clone())), 155);
        assert!(ddc.join("Compressed.ddp").is_file());
        assert!(!ddc.join("0").exists());
        assert!(!engine.join("Engine/Saved").exists());
        assert!(!home.join(".config/Epic/UnrealEngine").exists());
        assert!(home.join(".config/Epic").is_dir());
        assert!(engine.join("Engine/Binaries").is_dir());
    }
}
