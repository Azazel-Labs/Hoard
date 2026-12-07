//! When the disk or memory runs out, background work stops taking jobs instead of failing pack after pack. The job
//! that ran out goes back in the queue as it was, and nothing new starts until an admin resumes, having made room.
//! Free space is also looked at before work is handed out, so a nearly full disk pauses before anything breaks.

use std::path::{Path, PathBuf};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use hoard_core::Paused;

/// Below this much free space where Hoard writes (staging, scratch, the library), no new work starts.
pub(crate) const LOW_DISK: u64 = 2 << 30;
/// How often free space is looked at while work is being handed out.
const EVERY: Duration = Duration::from_secs(30);

/// What ran out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Short {
    Disk,
    Memory,
}

impl Short {
    fn as_str(self) -> &'static str {
        match self {
            Self::Disk => "disk",
            Self::Memory => "memory",
        }
    }
}

static PAUSED: Mutex<Option<Paused>> = Mutex::new(None);
static LAST_LOOK: Mutex<Option<Instant>> = Mutex::new(None);

fn paused_slot<R>(f: impl FnOnce(&mut Option<Paused>) -> R) -> R {
    f(&mut PAUSED.lock().unwrap_or_else(PoisonError::into_inner))
}

/// Why background work is paused, if it is.
pub(crate) fn current() -> Option<Paused> {
    paused_slot(|p| p.clone())
}

pub(crate) fn is_paused() -> bool {
    paused_slot(|p| p.is_some())
}

/// Stop handing out work. The first reason stands until it's resumed.
pub(crate) fn pause(short: Short, detail: String) {
    paused_slot(|p| {
        if p.is_some() {
            return;
        }
        tracing::error!(server_issue = true, short = short.as_str(), %detail, "background work paused: out of {}", short.as_str());
        *p = Some(Paused { short: short.as_str().to_owned(), detail, since: crate::db::now() });
    });
}

/// Hand out work again. Free space is looked at again at once, so a disk still nearly full pauses again.
pub(crate) fn resume() {
    paused_slot(|p| *p = None);
    *LAST_LOOK.lock().unwrap_or_else(PoisonError::into_inner) = None;
    tracing::info!("background work resumed");
}

/// What an error says ran out, if it says the disk or memory did.
pub(crate) fn ran_out(error: &anyhow::Error) -> Option<Short> {
    for cause in error.chain() {
        if let Some(io) = cause.downcast_ref::<std::io::Error>() {
            match io.kind() {
                std::io::ErrorKind::StorageFull | std::io::ErrorKind::QuotaExceeded => return Some(Short::Disk),
                std::io::ErrorKind::OutOfMemory => return Some(Short::Memory),
                _ => {}
            }
        }
    }
    said_ran_out(&format!("{error:#}"))
}

/// What a message says ran out, if it says the disk or memory did: for errors kept as text, such as a failed job's.
pub(crate) fn said_ran_out(message: &str) -> Option<Short> {
    // Errors that come through as text (the library's store, another program, Unreal Editor's output) say it in the
    // system's words.
    const DISK: &[&str] = &[
        "no space left on device",
        "os error 28)",
        "not enough space on the disk",
        "disk quota exceeded",
        "the disk is full",
    ];
    const MEMORY: &[&str] = &[
        "cannot allocate memory",
        "out of memory",
        "os error 12)",
        "not enough memory resources",
        "not enough memory",
    ];
    let text = message.to_ascii_lowercase();
    if DISK.iter().any(|s| text.contains(s)) {
        Some(Short::Disk)
    } else if MEMORY.iter().any(|s| text.contains(s)) {
        Some(Short::Memory)
    } else {
        None
    }
}

/// Where Hoard writes while it works: what a full disk stops.
pub(crate) fn work_dirs(cfg: &crate::config::Config) -> Vec<PathBuf> {
    vec![cfg.staging_dir(), cfg.tmp_dir(), cfg.blobs_dir()]
}

/// The least free space among `dirs`, and where, from the disks they're on. A folder on no disk the system lists (a
/// network share, say) is left out; None when the disks can't be listed at all.
pub(crate) fn least_free(dirs: &[PathBuf]) -> Option<(u64, PathBuf)> {
    let disks = sysinfo::Disks::new_with_refreshed_list().ok()?;
    dirs.iter()
        .filter_map(|dir| {
            let dir = existing(dir)?;
            let disk = disks
                .iter()
                .filter(|d| dir.starts_with(d.mount_point()))
                .max_by_key(|d| d.mount_point().as_os_str().len())?;
            Some((disk.available_space(), dir))
        })
        .min_by_key(|(free, _)| *free)
}

/// `dir`, or the nearest folder above it that exists, made absolute with links followed.
fn existing(dir: &Path) -> Option<PathBuf> {
    let mut at = std::path::absolute(dir).ok()?;
    loop {
        if let Ok(real) = dunce_canonical(&at) {
            return Some(real);
        }
        if !at.pop() {
            return None;
        }
    }
}

/// `canonicalize`, without Windows' `\\?\` prefix, which no disk's mount point has.
fn dunce_canonical(p: &Path) -> std::io::Result<PathBuf> {
    let real = std::fs::canonicalize(p)?;
    #[cfg(windows)]
    if let Some(rest) = real.to_str().and_then(|s| s.strip_prefix(r"\\?\"))
        && !rest.starts_with("UNC\\")
    {
        return Ok(PathBuf::from(rest));
    }
    Ok(real)
}

/// Pause when free space where Hoard writes is below [`LOW_DISK`]; looked at once every [`EVERY`] at most.
pub(crate) async fn look_at_disk(cfg: &crate::config::Config) {
    {
        let mut last = LAST_LOOK.lock().unwrap_or_else(PoisonError::into_inner);
        if last.is_some_and(|t| t.elapsed() < EVERY) {
            return;
        }
        *last = Some(Instant::now());
    }
    let dirs = work_dirs(cfg);
    let Ok(Some((free, dir))) = tokio::task::spawn_blocking(move || least_free(&dirs)).await else { return };
    if free < LOW_DISK {
        pause(
            Short::Disk,
            format!("only {} free on the disk holding {}", crate::maintenance::human_bytes(free), dir.display()),
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_full_disk_and_no_memory_are_told_apart_from_other_failures() {
        let full = anyhow::Error::from(std::io::Error::from(std::io::ErrorKind::StorageFull)).context("writing a blob");
        assert_eq!(ran_out(&full), Some(Short::Disk));
        let store = anyhow::anyhow!(
            "Generic LocalFileSystem error: Unable to copy data to file: No space left on device (os error 28)"
        );
        assert_eq!(ran_out(&store), Some(Short::Disk));
        assert_eq!(ran_out(&anyhow::anyhow!("Cannot allocate memory (os error 12)")), Some(Short::Memory));
        assert_eq!(ran_out(&anyhow::anyhow!("unexpected end of file")), None);
        assert_eq!(ran_out(&anyhow::anyhow!("bad header (os error 280)")), None);
    }

    #[test]
    fn free_space_is_found_for_a_folder_that_does_not_exist_yet() {
        let dir = tempfile::tempdir().unwrap();
        let found = least_free(&[dir.path().join("not/made/yet")]);
        // Some sandboxes list no disks at all; where there are, the folder's disk is found.
        if sysinfo::Disks::new_with_refreshed_list().is_ok_and(|d| !d.is_empty()) {
            assert!(found.is_some());
        }
    }
}
