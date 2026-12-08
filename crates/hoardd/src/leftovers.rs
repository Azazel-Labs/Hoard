//! What work cut short leaves behind, put right when the server starts, before any work is handed out: maintenance
//! runs the stop interrupted, the scratch folders that a crash or a stop left (all of the cache's `tmp`, the Unreal
//! worker's, and an editor installation cut off partway), the caches Hoard's own Unreal Editor kept between runs
//! before they went in the worker's scratch, and work that failed only because the disk or memory ran out.

use std::path::{Path, PathBuf};

use crate::config::Config;

/// Put right what work cut short left behind. Before the workers start, so no run's scratch is taken for a leftover
/// and what's queued again is handed out with the rest.
pub(crate) async fn put_right(state: &crate::AppState) -> anyhow::Result<()> {
    crate::maintenance::mark_interrupted(&*state.pool.get()?)?;
    clear_scratch(&state.cfg);
    retry_what_ran_out(state).await;
    Ok(())
}

/// Clear the scratch no work is using and, for Hoard's own editor, what it cached between runs. What goes is listed
/// now, before any work is handed out, so work that starts later keeps its own; the removing, which can take a while
/// for a cache that grew for months, happens on a thread of its own.
fn clear_scratch(cfg: &Config) {
    let unreal = cfg.tools_dir().join("unreal");
    let mut scratch = Vec::new();
    // Everything in the cache's `tmp` is one piece of work's, and none is running yet.
    scratch.extend(entries(&cfg.tmp_dir(), |_| true));
    // The managed worker's scratch, with the throwaway projects inside it.
    scratch.extend(entries(&cfg.tools_dir(), |name| name.starts_with("unreal-worker-")));
    // An editor installation stopped partway; a finished Epic download is kept for trying the install again.
    scratch.extend(entries(&unreal, |name| {
        name.starts_with(".install-") || (name.starts_with(".epic-") && !name.ends_with("-download"))
    }));
    // The worker keeps the editor's caches in its own scratch now, so the ones these held aren't written again.
    let editor =
        crate::tools::editor_downloads(cfg).then(|| (engines(&unreal), std::env::var_os("HOME").map(PathBuf::from)));
    if scratch.is_empty() && editor.is_none() {
        return;
    }
    std::thread::spawn(move || {
        let mut freed: u64 = scratch.iter().map(|d| remove(d)).sum();
        if let Some((engines, home)) = editor {
            freed += clear_editor_caches(&engines, home);
        }
        if freed > 0 {
            tracing::info!(mb = freed >> 20, "cleared what work cut short left behind");
        }
    });
}

/// What's in `dir` whose name `wanted` says goes.
fn entries(dir: &Path, wanted: impl Fn(&str) -> bool) -> Vec<PathBuf> {
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    entries.flatten().filter(|e| wanted(&e.file_name().to_string_lossy())).map(|e| e.path()).collect()
}

/// The engines installed in `unreal`: an image's under its tree, an Epic download's at the top of its folder.
fn engines(unreal: &Path) -> Vec<PathBuf> {
    entries(unreal, |name| !name.starts_with('.'))
        .into_iter()
        .flat_map(|dir| [dir.join(crate::unreal_editor::TREE), dir])
        .filter(|root| root.join("Engine").is_dir())
        .collect()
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
/// Zen's store, saved logs and settings. The worker now keeps these in its scratch, so they only ever grew
/// before that. The engine's shipped cache files (`.ddp`) stay.
fn clear_editor_caches(engines: &[PathBuf], home: Option<PathBuf>) -> u64 {
    let mut freed = 0;
    let mut whole = Vec::new();
    for engine in engines {
        let ddc = engine.join("Engine/DerivedDataCache");
        if let Ok(entries) = std::fs::read_dir(&ddc) {
            for e in entries.flatten() {
                if e.file_type().is_ok_and(|t| t.is_dir()) {
                    freed += remove(&e.path());
                }
            }
        }
        whole.push(engine.join("Engine/Saved"));
    }
    if let Some(home) = home {
        // Where Unreal on Linux keeps its user folder; the container's HOME is Hoard's.
        whole.push(home.join(".config/Epic/UnrealEngine"));
    }
    for dir in whole {
        if dir.exists() {
            freed += remove(&dir);
        }
    }
    freed
}

/// Remove a folder or file, returning its size if it went.
fn remove(path: &Path) -> u64 {
    let dir = path.is_dir();
    let size = if dir { crate::maintenance::dir_size(path) } else { std::fs::metadata(path).map_or(0, |m| m.len()) };
    match if dir { std::fs::remove_dir_all(path) } else { std::fs::remove_file(path) } {
        Ok(()) => size,
        Err(error) => {
            tracing::warn!(path = %path.display(), %error, "could not clear what work cut short left behind");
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
        let unreal = dir.path().join("unreal");
        // As the image installer lays it out, and an Epic download beside it, and one stopped partway.
        let engine = unreal.join("0123abcd").join(crate::unreal_editor::TREE);
        let epic = unreal.join("epic-5.8");
        std::fs::create_dir_all(epic.join("Engine/Saved/Crashes")).unwrap();
        std::fs::write(epic.join("Engine/Saved/Crashes/c.dmp"), [0u8; 7]).unwrap();
        std::fs::create_dir_all(unreal.join(".install-0123abcd-x/Engine")).unwrap();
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

        let engines = engines(&unreal);
        assert_eq!(engines.len(), 2, "{engines:?}");
        assert_eq!(clear_editor_caches(&engines, Some(home.clone())), 162);
        assert!(!epic.join("Engine/Saved").exists());
        assert!(ddc.join("Compressed.ddp").is_file());
        assert!(!ddc.join("0").exists());
        assert!(!engine.join("Engine/Saved").exists());
        assert!(!home.join(".config/Epic/UnrealEngine").exists());
        assert!(home.join(".config/Epic").is_dir());
        assert!(engine.join("Engine/Binaries").is_dir());
    }
}
