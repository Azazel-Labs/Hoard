//! Hoard's cache limit: the most room the cache may take on the disk, Unreal Editor included, and the free space Hoard
//! leaves on every disk it writes to.
//!
//! The cache is everything Hoard keeps besides the library and the database: thumbnails and previews, imports being
//! unpacked, conversions' scratch, the Unreal Editor it installed and the Unreal export's throwaway projects, the other
//! programs and models it downloaded. It's measured in the background (see [`start`]), and the limit holds in three
//! ways:
//!
//! - **Before work starts.** No job, Unreal export or editor installation starts while the cache is at its limit, and
//!   an editor installation that's sure not to fit isn't started at all. When the cache is back under (work finished,
//!   the limit raised), the queue starts again by itself.
//! - **During work.** Long work asks [`check`] as it goes, and stops when the cache reaches its limit or the disk is
//!   nearly full. The job goes back in the queue as it was, and the queue waits for an admin to make room (see
//!   `pause`), since running it again as it was would only stop at the same place.
//! - **Making room.** What the cache keeps that nothing needs any more goes first: a downloaded editor archive kept to
//!   install again, and editors no longer chosen (see `unreal_editor::let_go_of_others`).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use hoard_core::CacheUsage;
use tokio::sync::Notify;

use crate::maintenance::human_bytes;

/// The limit until it's changed in Settings → Performance, in MiB: 200 GB. Hoard's own Unreal Editor takes about 50 GB
/// installed, with its download beside it for a while and its shaders up to 8 GB, and the thumbnails and previews count
/// too: about 83 KB an asset, so a library of a million assets has some 80 GB of them, which nothing here can free. At
/// 100 GB a big library with Unreal Editor reached the limit as soon as it started, and stopped every import. Without
/// Unreal Editor most caches stay far below this.
pub(crate) const DEFAULT_LIMIT_MB: u64 = 200 << 10;
/// The least the limit can be set to, in MiB.
pub(crate) const MIN_LIMIT_MB: u64 = 5 << 10;
/// How much room an editor archive takes once unpacked, for every byte of it, to judge whether it can fit before it's
/// downloaded. A guess on the generous side: what holds the limit is [`check`], as the archive unpacks.
const UNPACKED_PER_ZIPPED: u64 = 3;
/// How often free space is looked at. Cheap: the system knows.
const LOOK_EVERY: Duration = Duration::from_secs(2);
/// How often the cache's work folders are measured, at most: walking them takes a moment.
const WALK_EVERY: Duration = Duration::from_secs(15);
/// How often the parts that change slowly (thumbnails, programs, models) are measured again.
const SLOW_EVERY: Duration = Duration::from_mins(5);
/// The least time between two walks, however fast the disk is filling.
const WALK_GAP: Duration = Duration::from_secs(2);
/// Free space falling this much since the last walk means something is writing fast: measure again now.
const FALLING: u64 = 1 << 30;

static LIMIT: AtomicU64 = AtomicU64::new(DEFAULT_LIMIT_MB << 20);
/// The cache's size as last measured; 0 until it has been.
static USED: AtomicU64 = AtomicU64::new(0);
static MEASURED: AtomicBool = AtomicBool::new(false);
/// The least free space among the disks Hoard writes to; `u64::MAX` until it has been looked at.
static FREE: AtomicU64 = AtomicU64::new(u64::MAX);
static LAST: Mutex<Option<Measured>> = Mutex::new(None);
static WAKE: Notify = Notify::const_new();

/// The last measurement, with where the least free space is.
#[derive(Clone, Debug, Default)]
struct Measured {
    usage: CacheUsage,
    free_at: Option<PathBuf>,
}

/// Why work stopped: the cache is at its limit. Carried inside an [`std::io::Error`] of kind `QuotaExceeded`, so what
/// already stops for a full disk stops for this too, and `pause::ran_out` tells the two apart.
#[derive(Debug)]
pub(crate) struct CacheFull {
    used: u64,
    limit: u64,
}

impl std::fmt::Display for CacheFull {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        // `pause::said_ran_out` knows it by these words.
        write!(
            f,
            "Hoard's cache is at its limit: {} used of {} (raise the limit in Settings → Performance)",
            human_bytes(self.used),
            human_bytes(self.limit)
        )
    }
}

impl std::error::Error for CacheFull {}

/// Set the limit, in MiB, from the settings in effect.
pub(crate) fn set_limit_mb(mb: u64) {
    LIMIT.store(mb.max(MIN_LIMIT_MB).saturating_mul(1 << 20), Ordering::Relaxed);
    WAKE.notify_one();
}

pub(crate) fn limit() -> u64 {
    LIMIT.load(Ordering::Relaxed)
}

/// Measure again now, rather than at the next turn (after work that freed or took room).
pub(crate) fn measure_soon() {
    WAKE.notify_one();
}

/// Whether there's room to carry on: the cache under its limit and the disks above `pause::LOW_DISK` free. Cheap
/// enough to ask between any two steps of long work, as it reads the last measurement.
pub(crate) fn check() -> std::io::Result<()> {
    let free = FREE.load(Ordering::Relaxed);
    if free < crate::pause::LOW_DISK {
        let at = last().free_at.map_or_default(|p| p.display().to_string());
        return Err(std::io::Error::new(
            std::io::ErrorKind::StorageFull,
            format!("only {} free on the disk holding {at}", human_bytes(free)),
        ));
    }
    let (used, limit) = (USED.load(Ordering::Relaxed), limit());
    if MEASURED.load(Ordering::Relaxed) && used >= limit {
        return Err(std::io::Error::new(std::io::ErrorKind::QuotaExceeded, CacheFull { used, limit }));
    }
    Ok(())
}

/// What's wrong with starting new work, in words for the paused banner: the cache at its limit, with what takes it.
pub(crate) fn over() -> Option<String> {
    let (used, limit) = (USED.load(Ordering::Relaxed), limit());
    if !MEASURED.load(Ordering::Relaxed) || used < limit {
        return None;
    }
    let u = last().usage;
    Some(format!(
        "{}: Unreal Editor {}, work under way {}, previews {}, tools and models {}",
        CacheFull { used, limit },
        human_bytes(u.unreal_editor),
        human_bytes(u.work),
        human_bytes(u.previews),
        human_bytes(u.tools),
    ))
}

/// The least free space among the disks Hoard writes to, and where, as last looked at.
pub(crate) fn least_free() -> Option<(u64, PathBuf)> {
    let free = FREE.load(Ordering::Relaxed);
    (free != u64::MAX).then(|| (free, last().free_at.unwrap_or_default()))
}

/// How much more the cache may take before it's at its limit, and before a disk is down to `pause::LOW_DISK`.
pub(crate) fn left() -> u64 {
    let free = FREE.load(Ordering::Relaxed).saturating_sub(crate::pause::LOW_DISK);
    limit().saturating_sub(USED.load(Ordering::Relaxed)).min(free)
}

/// Why an Unreal Editor installation wasn't started: it can't fit (see [`editor_fits`]).
#[derive(Debug)]
pub(crate) struct WontFit(String);

impl std::fmt::Display for WontFit {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str(&self.0)
    }
}

impl std::error::Error for WontFit {}

/// Whether an error says work stopped, or wasn't started, for want of room: the cache at its limit or a disk nearly
/// full.
pub(crate) fn short_of_room(error: &anyhow::Error) -> bool {
    error.chain().any(<dyn std::error::Error>::is::<WontFit>)
        || crate::pause::ran_out(error).is_some_and(|s| s != crate::pause::Short::Memory)
}

/// Whether an Unreal Editor archive of `zipped` bytes, `downloaded` or not yet, can be downloaded and unpacked within
/// the limit; in words for the editor's status when it can't.
pub(crate) fn editor_fits(zipped: u64, downloaded: bool) -> Result<(), WontFit> {
    if !MEASURED.load(Ordering::Relaxed) {
        return Ok(());
    }
    let need = zipped.saturating_mul(UNPACKED_PER_ZIPPED) + if downloaded { 0 } else { zipped };
    let left = left();
    if need <= left {
        return Ok(());
    }
    Err(WontFit(format!(
        "Unreal Editor needs about {} to download and install, and only {} is left: Hoard's cache may take {} \
         (Settings → Performance), and the disk keeps {} free. Raise the limit or make room, then select Automatic again",
        human_bytes(need),
        human_bytes(left),
        human_bytes(limit()),
        human_bytes(crate::pause::LOW_DISK),
    )))
}

/// The last measurement, for the portal.
pub(crate) fn usage() -> Option<CacheUsage> {
    MEASURED.load(Ordering::Relaxed).then(|| CacheUsage { limit: limit(), ..last().usage })
}

fn last() -> Measured {
    LAST.lock().unwrap_or_else(PoisonError::into_inner).clone().unwrap_or_default()
}

/// Keep the cache measured, and make room when it's over its limit, for as long as the server runs.
pub(crate) fn start(state: &crate::AppState) {
    set_limit_mb(state.settings.get().cache_limit_mb);
    let state = std::sync::Arc::clone(state);
    tokio::spawn(async move {
        let mut cache = Walker::new(&state.cfg);
        let mut walked: Option<(Instant, u64)> = None;
        loop {
            let dirs = free_dirs(&state);
            let free = tokio::task::spawn_blocking(move || crate::pause::least_free(&dirs)).await.ok().flatten();
            if let Some((free, at)) = &free {
                FREE.store(*free, Ordering::Relaxed);
                LAST.lock().unwrap_or_else(PoisonError::into_inner).get_or_insert_default().free_at = Some(at.clone());
            }
            let free = free.map(|(f, _)| f);
            let due = walked.is_none_or(|(at, free_then)| {
                let falling = free.is_some_and(|now| free_then.saturating_sub(now) >= FALLING);
                at.elapsed() >= WALK_EVERY || (falling && at.elapsed() >= WALK_GAP)
            });
            if due {
                cache = walk(cache).await;
                walked = Some((Instant::now(), free.unwrap_or(0)));
                if USED.load(Ordering::Relaxed) >= limit() && make_room(&state.cfg).await > 0 {
                    cache = walk(cache).await;
                }
            }
            tokio::select! {
                () = WAKE.notified() => walked = None,
                () = tokio::time::sleep(LOOK_EVERY) => {}
            }
        }
    });
}

/// Measure the cache on a thread of its own, and publish what it found.
async fn walk(mut cache: Walker) -> Walker {
    let cache = tokio::task::spawn_blocking(move || {
        let usage = cache.measure();
        let limit = limit();
        USED.store(usage.used, Ordering::Relaxed);
        MEASURED.store(true, Ordering::Relaxed);
        let mut last = LAST.lock().unwrap_or_else(PoisonError::into_inner);
        let at = last.as_ref().and_then(|m| m.free_at.clone());
        let free = FREE.load(Ordering::Relaxed);
        *last = Some(Measured {
            usage: CacheUsage {
                limit,
                free: if free == u64::MAX { 0 } else { free },
                free_floor: crate::pause::LOW_DISK,
                ..usage
            },
            free_at: at,
        });
        cache
    })
    .await;
    // A walk that panicked measures again from nothing.
    cache.unwrap_or_default()
}

/// The disks Hoard writes to: its cache's and the library's on this machine.
fn free_dirs(state: &crate::AppState) -> Vec<PathBuf> {
    let mut dirs = crate::pause::work_dirs(&state.cfg);
    dirs.extend([state.cfg.thumbs_dir(), state.cfg.tools_dir()]);
    dirs.extend(state.blobs.local_dirs());
    dirs
}

/// Remove what the cache keeps that nothing needs: the downloaded Unreal Editor archive kept to install again, unless
/// an installation is under way. Returns the bytes freed.
async fn make_room(cfg: &crate::config::Config) -> u64 {
    if crate::unreal_editor::busy() {
        return 0;
    }
    let unreal = cfg.tools_dir().join("unreal");
    tokio::task::spawn_blocking(move || {
        let Ok(entries) = std::fs::read_dir(&unreal) else { return 0 };
        let mut freed = 0;
        for e in entries.flatten() {
            let name = e.file_name().to_string_lossy().into_owned();
            if name.starts_with(".epic-") && name.ends_with("-download") {
                let size = crate::maintenance::dir_size(&e.path());
                match std::fs::remove_dir_all(e.path()) {
                    Ok(()) => {
                        tracing::info!(freed = %human_bytes(size), "removed a downloaded Unreal Editor archive to keep the cache under its limit");
                        freed += size;
                    }
                    Err(error) => tracing::warn!(path = %e.path().display(), %error, "could not remove a downloaded Unreal Editor archive"),
                }
            }
        }
        freed
    })
    .await
    .unwrap_or(0)
}

/// Measures the cache's parts, keeping what's slow to measure and changes little: each finished editor installation,
/// which never changes, and the thumbnails, programs and models, measured again every [`SLOW_EVERY`].
#[derive(Default)]
struct Walker {
    thumbs: PathBuf,
    staging: PathBuf,
    tmp: PathBuf,
    tools: PathBuf,
    models: PathBuf,
    kept: PathBuf,
    /// Finished editor installations, by folder.
    editors: HashMap<PathBuf, u64>,
    /// Thumbnails, and programs and models, as last measured, and when.
    slow: Option<(Instant, u64, u64)>,
}

impl Walker {
    fn new(cfg: &crate::config::Config) -> Self {
        Self {
            thumbs: cfg.thumbs_dir(),
            staging: cfg.staging_dir(),
            tmp: cfg.tmp_dir(),
            tools: cfg.tools_dir(),
            models: cfg.models_dir(),
            kept: cfg.kept_dir(),
            ..Self::default()
        }
    }

    fn measure(&mut self) -> CacheUsage {
        let size = crate::maintenance::dir_size;
        let mut unreal_editor = 0;
        let mut work = size(&self.staging) + size(&self.tmp);
        let mut tools = 0;
        // Hoard's own editors, finished (kept) and under way (measured each time), and the export worker's scratch.
        let unreal = self.tools.join("unreal");
        let mut editors = HashMap::new();
        for (path, name, dir) in entries(&unreal) {
            if !dir {
                unreal_editor += file_size(&path);
            } else if !name.starts_with('.')
                && (path.join(".complete").is_file() || path.join(".complete.json").is_file())
            {
                let n = self.editors.get(&path).copied().unwrap_or_else(|| size(&path));
                editors.insert(path, n);
                unreal_editor += n;
            } else {
                unreal_editor += size(&path);
            }
        }
        self.editors = editors;
        let slow = self.slow.filter(|(at, ..)| at.elapsed() < SLOW_EVERY);
        let (previews, other_tools) = if let Some((_, previews, other)) = slow {
            (previews, other)
        } else {
            let previews = size(&self.thumbs);
            let mut other = size(&self.models) + size(&self.kept);
            for (path, name, dir) in entries(&self.tools) {
                if dir && (name == "unreal" || name.starts_with("unreal-worker-")) {
                    continue;
                }
                other += if dir { size(&path) } else { file_size(&path) };
            }
            self.slow = Some((Instant::now(), previews, other));
            (previews, other)
        };
        for (path, name, dir) in entries(&self.tools) {
            if dir && name.starts_with("unreal-worker-") {
                work += size(&path);
            }
        }
        tools += other_tools;
        CacheUsage {
            used: unreal_editor + work + previews + tools,
            unreal_editor,
            work,
            previews,
            tools,
            ..CacheUsage::default()
        }
    }
}

/// What's in `dir`: each entry's path, name, and whether it's a folder (not following links).
fn entries(dir: &Path) -> Vec<(PathBuf, String, bool)> {
    let Ok(entries) = std::fs::read_dir(dir) else { return Vec::new() };
    entries
        .flatten()
        .map(|e| {
            let is_dir = e.file_type().is_ok_and(|t| t.is_dir());
            (e.path(), e.file_name().to_string_lossy().into_owned(), is_dir)
        })
        .collect()
}

fn file_size(path: &Path) -> u64 {
    std::fs::symlink_metadata(path).map_or(0, |m| m.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn write(path: &Path, bytes: usize) {
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, vec![0u8; bytes]).unwrap();
    }

    #[test]
    fn every_part_of_the_cache_is_counted_and_the_library_is_not() {
        let dir = tempfile::tempdir().unwrap();
        let data = dir.path().join("data");
        // No cache folder of its own: the cache is in the data folder, beside the database and the library.
        let mut cfg = crate::config::Config::desktop(
            data.clone(),
            data.clone(),
            dir.path().join("web"),
            "127.0.0.1:0".parse().unwrap(),
        );
        cfg.cache_dir = None;
        write(&data.join("hoard.db"), 1000);
        write(&data.join("library/ab/cd/file"), 2000);
        write(&data.join("backups/b.db"), 3000);
        write(&cfg.thumbs_dir().join("ab/thumb"), 10);
        write(&cfg.staging_dir().join("pack/a.png"), 20);
        write(&cfg.tmp_dir().join("convert-1/x"), 30);
        write(&cfg.tools_dir().join("blender/blender"), 40);
        write(&cfg.tools_dir().join("unreal/0123/.complete"), 1);
        write(&cfg.tools_dir().join("unreal/0123/home/ue4/UnrealEngine/Engine/editor"), 50);
        write(&cfg.tools_dir().join("unreal/.epic-5.8-download/editor.zip"), 60);
        write(&cfg.tools_dir().join("unreal-worker-xyz/project/Content/a.uasset"), 70);
        write(&cfg.models_dir().join("siglip/model.onnx"), 80);
        write(&cfg.kept_dir().join("sizes"), 90);

        let mut walker = Walker::new(&cfg);
        let u = walker.measure();
        assert_eq!(u.unreal_editor, 111);
        assert_eq!(u.work, 120);
        assert_eq!(u.previews, 10);
        assert_eq!(u.tools, 210);
        assert_eq!(u.used, 451);

        // A finished editor isn't walked again; scratch is.
        write(&cfg.tools_dir().join("unreal/0123/home/ue4/UnrealEngine/Engine/more"), 1000);
        write(&cfg.tmp_dir().join("convert-1/y"), 5);
        let u = walker.measure();
        assert_eq!(u.unreal_editor, 111);
        assert_eq!(u.work, 125);
    }

    #[test]
    fn a_full_cache_reads_as_its_own_shortage() {
        let full =
            std::io::Error::new(std::io::ErrorKind::QuotaExceeded, CacheFull { used: 101 << 30, limit: 100 << 30 });
        let error = anyhow::Error::from(full).context("exporting a share");
        assert_eq!(crate::pause::ran_out(&error), Some(crate::pause::Short::Cache));
        // Kept as text, as a failed job's error is.
        assert_eq!(crate::pause::said_ran_out(&format!("{error:#}")), Some(crate::pause::Short::Cache));
        // A disk quota the system enforces is still the disk.
        let quota = anyhow::Error::from(std::io::Error::from(std::io::ErrorKind::QuotaExceeded));
        assert_eq!(crate::pause::ran_out(&quota), Some(crate::pause::Short::Disk));
    }
}
