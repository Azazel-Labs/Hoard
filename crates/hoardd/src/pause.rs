//! When the disk or memory runs out, background work stops taking jobs instead of failing pack after pack. The job
//! that ran out goes back in the queue as it was, and nothing new starts until an admin resumes, having made room.
//! Free space is also looked at before work is handed out, so a nearly full disk pauses before anything breaks, and
//! so is Hoard's cache limit (see `room`): at the limit nothing new starts, and the queue starts again by itself once
//! the cache is back under it.

use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Mutex, PoisonError};

use hoard_core::Paused;

/// Below this much free space where Hoard writes (staging, scratch, the library), no new work starts.
pub(crate) const LOW_DISK: u64 = 2 << 30;

/// What ran out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Short {
    Disk,
    Memory,
    /// Hoard's cache reached its limit (Settings → Performance).
    Cache,
}

impl Short {
    fn as_str(self) -> &'static str {
        match self {
            Self::Disk => "disk",
            Self::Memory => "memory",
            Self::Cache => "cache",
        }
    }
}

static PAUSED: Mutex<Option<Paused>> = Mutex::new(None);
/// The pause came from looking before work started, not from work that stopped: it ends by itself once there's room
/// again. Work stopped partway would only stop at the same place if it ran again as it was, so that waits for an admin.
static CLEARS_ITSELF: AtomicBool = AtomicBool::new(false);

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
    pause_as(short, detail, false);
}

fn pause_as(short: Short, detail: String, clears_itself: bool) {
    paused_slot(|p| {
        if let Some(was) = p {
            // Work that stopped for want of room makes a pause that clears itself one that waits.
            if !clears_itself && CLEARS_ITSELF.load(Ordering::Relaxed) {
                CLEARS_ITSELF.store(false, Ordering::Relaxed);
                *was = Paused { short: short.as_str().to_owned(), detail, since: crate::db::now() };
            }
            return;
        }
        CLEARS_ITSELF.store(clears_itself, Ordering::Relaxed);
        if short == Short::Cache {
            tracing::warn!(server_issue = true, short = short.as_str(), %detail, "background work paused: Hoard's cache is at its limit");
        } else {
            tracing::error!(server_issue = true, short = short.as_str(), %detail, "background work paused: out of {}", short.as_str());
        }
        *p = Some(Paused { short: short.as_str().to_owned(), detail, since: crate::db::now() });
    });
}

/// Hand out work again. Free space and the cache are looked at again before the next job, so a disk still nearly
/// full, or a cache still at its limit, pauses again.
pub(crate) fn resume() {
    paused_slot(|p| *p = None);
    CLEARS_ITSELF.store(false, Ordering::Relaxed);
    tracing::info!("background work resumed");
}

/// Whether work is paused only because the cache is at its limit.
pub(crate) fn paused_for_cache() -> bool {
    paused_slot(|p| p.as_ref().is_some_and(|p| p.short == Short::Cache.as_str()))
}

/// What an error says ran out, if it says the disk or memory did.
pub(crate) fn ran_out(error: &anyhow::Error) -> Option<Short> {
    for cause in error.chain() {
        if cause.is::<crate::room::CacheFull>() {
            return Some(Short::Cache);
        }
        if let Some(io) = cause.downcast_ref::<std::io::Error>() {
            if io.get_ref().is_some_and(<dyn std::error::Error + Send + Sync>::is::<crate::room::CacheFull>) {
                return Some(Short::Cache);
            }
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
    // `room::CacheFull`'s words.
    if text.contains("hoard's cache is at its limit") {
        Some(Short::Cache)
    } else if DISK.iter().any(|s| text.contains(s)) {
        Some(Short::Disk)
    } else if MEMORY.iter().any(|s| text.contains(s)) {
        Some(Short::Memory)
    } else {
        None
    }
}

/// Where Hoard writes while it works: what a full disk stops. `room` adds the library's folders on this machine.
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

/// The memory a further job may not start below: a fifth of the machine's, and never under 4 GiB. Reading a big pack,
/// converting it or redrawing its models can each take gigabytes, so more workers in Settings only run more at once
/// while there's that much to spare.
fn memory_reserve(total: u64) -> u64 {
    (total / 5).max(4 << 30)
}

/// When a job is already running and too little memory is free for another (see [`memory_reserve`]): how much is
/// free, and how much a further job needs. Read from the system each time it's asked, which is cheap.
pub(crate) fn short_of_memory() -> Option<(u64, u64)> {
    let mut sys = sysinfo::System::new().ok()?;
    sys.refresh_memory();
    let (free, total) = (sys.available_memory(), sys.total_memory());
    let reserve = memory_reserve(total);
    (total > 0 && free < reserve).then_some((free, reserve))
}

/// Before work is handed out: pause when free space where Hoard writes is below [`LOW_DISK`], or when Hoard's cache is
/// at its limit; and end a pause for the cache that came from here once the cache is back under its limit. Reads what
/// `room` last measured, so it's cheap.
pub(crate) fn look_at_disk() {
    if let Some((free, dir)) = crate::room::least_free()
        && free < LOW_DISK
    {
        pause(
            Short::Disk,
            format!("only {} free on the disk holding {}", crate::maintenance::human_bytes(free), dir.display()),
        );
        return;
    }
    match crate::room::over() {
        Some(detail) => pause_as(Short::Cache, detail, true),
        None if CLEARS_ITSELF.load(Ordering::Relaxed) && paused_for_cache() => {
            resume();
            tracing::info!("the cache is back under its limit");
        }
        None => {}
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_further_job_needs_a_fifth_of_memory_and_at_least_4_gib() {
        assert_eq!(memory_reserve(32 << 30), (32 << 30) / 5);
        assert_eq!(memory_reserve(8 << 30), 4 << 30);
        assert_eq!(memory_reserve(0), 4 << 30);
    }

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
