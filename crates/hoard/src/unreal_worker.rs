//! `hoard unreal-worker`: converts the Unreal packages a Hoard server can't convert by itself (meshes, animations,
//! textures imported uncompressed, which Unreal stores Oodle-compressed) by running Unreal Editor headless on this
//! machine.
//!
//! For each pack with waiting packages it rebuilds a throwaway project, putting every package back at the
//! `/Game/...` path its references expect, runs the bundled export script, uploads the FBX/PNG/WAV results as
//! replacements as they're made, and asks the server to re-analyze the pack. If the editor crashes, it's started again
//! for the rest. A big pack is done a share at a time, each share with only the packages it loads, so the scratch it
//! takes stays bounded; each result is deleted once it's uploaded, and the throwaway project goes when the pack is done,
//! however it ended.
#![expect(clippy::print_stdout, reason = "the CLI worker reports its progress; the managed worker shares that output")]

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::sync::{Mutex, PoisonError};
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail};
use hoard_core::{Asset, PendingPackage, SearchQuery};
use hoard_unreal::editor::{End, Entry, JOURNAL, Journal, Mode, Plan, REPORT, descriptor};

use crate::Client;

/// The editor-side export script, shipped inside the binary.
const EXPORT_SCRIPT: &str = include_str!("../../../tools/unreal_export.py");
const SCRIPT_NAME: &str = "hoard_unreal_export.py";
const PROJECT: &str = "project/HoardWorker.uproject";

#[derive(Debug, Clone, clap::Args)]
#[expect(clippy::struct_excessive_bools, reason = "command-line switches")]
pub struct WorkerArgs {
    /// Unreal Editor command-line executable (`UnrealEditor-Cmd.exe`, `UnrealEditor-Cmd`).
    #[arg(long, env = "HOARD_UNREAL_EDITOR")]
    editor: PathBuf,
    /// The project the editor was built for, if it was built for one: its `.uproject`, or its name when it's beside
    /// the engine. Exports load the plugins it uses; the project itself isn't opened.
    #[arg(long, env = "HOARD_UNREAL_PROJECT")]
    project: Option<String>,
    /// Keep each original package on the server after its export is uploaded (default: discard it).
    #[arg(long)]
    keep_originals: bool,
    /// Work through what's waiting, then exit (default: keep polling).
    #[arg(long)]
    once: bool,
    /// Seconds between polls.
    #[arg(long, default_value_t = 60)]
    poll: u64,
    /// Scratch folder for the temporary projects (default: the system temp folder).
    #[arg(long)]
    work_dir: Option<PathBuf>,
    /// Lay out the project and show what would run, without starting the editor or uploading.
    #[arg(long)]
    dry_run: bool,
    /// Seconds before an editor run is given up on.
    #[arg(long, default_value_t = 3600)]
    timeout: u64,
    /// Keep the editor's caches and user folder in the scratch folder, so the editor is left as it was found. The
    /// server's own editor does; one run by hand shares its caches with the person's work.
    #[arg(skip)]
    isolated: bool,
    /// Asked between steps, and every few seconds while the editor runs: an error stops the pack there, the editor
    /// with it. The server's own editor stops this way when its cache reaches its limit.
    #[arg(skip)]
    room: Option<fn() -> std::io::Result<()>>,
}

impl WorkerArgs {
    /// One sweep, managed and canceled by the server. Keep originals; pack completion applies its own policy.
    pub fn managed(editor: PathBuf, project: Option<String>, work_dir: PathBuf) -> Self {
        Self {
            editor,
            project,
            work_dir: Some(work_dir),
            keep_originals: true,
            once: true,
            poll: 60,
            dry_run: false,
            timeout: 3600,
            isolated: true,
            room: None,
        }
    }

    /// Stop when `room` says there's no room left to carry on.
    #[must_use]
    pub fn with_room(self, room: fn() -> std::io::Result<()>) -> Self {
        Self { room: Some(room), ..self }
    }

    fn room(&self) -> std::io::Result<()> {
        self.room.map_or(Ok(()), |room| room())
    }
}

/// How often the room is asked while the editor runs.
const ROOM_EVERY: Duration = Duration::from_secs(5);

/// Until `room` says there's no room left, its error then; forever without one.
async fn out_of_room(room: Option<fn() -> std::io::Result<()>>) -> std::io::Error {
    let Some(room) = room else { return std::future::pending().await };
    loop {
        tokio::time::sleep(ROOM_EVERY).await;
        if let Err(e) = room() {
            return e;
        }
    }
}

pub async fn run(client: &Client, args: &WorkerArgs) -> Result<()> {
    if !args.dry_run && !args.editor.is_file() {
        bail!("{} isn't a file; point --editor at UnrealEditor-Cmd", args.editor.display());
    }
    // A project that can't be read fails here, before any pack is downloaded.
    descriptor(&args.editor, args.project.as_deref())?;
    // Try every pending item once per sweep, including pages behind unresolved network/upload failures.
    let mut tried: HashSet<String> = HashSet::new();
    let mut failures = 0usize;
    let mut first: Option<anyhow::Error> = None;
    loop {
        let fresh = match fresh_pending(client, &tried).await {
            Ok(fresh) => fresh,
            Err(error) if args.once => return Err(error),
            Err(error) => {
                eprintln!("could not fetch pending exports: {error:#}");
                tokio::time::sleep(Duration::from_secs(args.poll.max(1))).await;
                continue;
            }
        };
        if fresh.is_empty() {
            if args.once {
                if let Some(e) = first {
                    // The first failure's own words, so whoever runs this can tell a full disk from a broken pack.
                    return Err(
                        e.context(format!("{failures} pack export(s) failed; see the editor output for details"))
                    );
                }
                println!("No unattempted packages remain in this sweep.");
                return Ok(());
            }
            tokio::time::sleep(Duration::from_secs(args.poll.max(1))).await;
            if !args.dry_run {
                tried.clear();
            }
            continue;
        }
        let mut by_pack: BTreeMap<String, Vec<PendingPackage>> = BTreeMap::new();
        for p in fresh {
            tried.insert(p.asset_id.clone());
            by_pack.entry(p.pack_id.clone()).or_default().push(p);
        }
        for (pack_id, items) in &by_pack {
            if held(pack_id).is_some() {
                continue;
            }
            match convert_pack(client, args, pack_id, items).await {
                Ok(()) => hold(pack_id, false),
                Err(e) => {
                    if !args.dry_run {
                        hold(pack_id, true);
                    }
                    eprintln!("pack {pack_id}: {e:#}");
                    first.get_or_insert(e);
                    failures += 1;
                }
            }
        }
    }
}

/// Packs whose last export failed, with how many times in a row and when they're tried again. An editor that
/// crashes on a pack would otherwise download all of it again every sweep.
static HELD: Mutex<BTreeMap<String, (u32, Instant)>> = Mutex::new(BTreeMap::new());

/// When a pack that failed is tried again, if it's still waiting for that.
fn held(pack_id: &str) -> Option<Instant> {
    let held = HELD.lock().unwrap_or_else(PoisonError::into_inner);
    held.get(pack_id).map(|(_, until)| *until).filter(|until| *until > Instant::now())
}

/// Wait longer after each failure in a row (10 min, 20, 40, ... a day at most); forget it after a success.
fn hold(pack_id: &str, failed: bool) {
    let mut held = HELD.lock().unwrap_or_else(PoisonError::into_inner);
    if !failed {
        held.remove(pack_id);
        return;
    }
    let n = held.get(pack_id).map_or(0, |(n, _)| *n);
    let wait = Duration::from_mins(10).saturating_mul(1 << n.min(8)).min(Duration::from_hours(24));
    held.insert(pack_id.to_owned(), (n + 1, Instant::now() + wait));
}

/// Page past unresolved assets already attempted in this sweep, so they cannot starve later packs.
async fn fresh_pending(client: &Client, tried: &HashSet<String>) -> Result<Vec<PendingPackage>> {
    let mut offset = 0u32;
    loop {
        let url = client.url(&format!("/api/unreal/pending?limit=500&offset={offset}"));
        let page: Vec<PendingPackage> = client.json(client.http.get(url)).await?;
        let count = page.len();
        let fresh: Vec<_> = page.into_iter().filter(|p| !tried.contains(&p.asset_id)).collect();
        if !fresh.is_empty() || count < 500 {
            return Ok(fresh);
        }
        offset = offset.checked_add(u32::try_from(count)?).context("too many pending packages")?;
    }
}

/// Every asset in a pack, a page at a time.
async fn pack_assets(client: &Client, pack_id: &str) -> Result<Vec<Asset>> {
    let mut out = Vec::new();
    loop {
        let q = SearchQuery {
            pack: Some(pack_id.to_owned()),
            limit: Some(500),
            offset: Some(u32::try_from(out.len())?),
            sort: Some("old".into()), // stable order for paging
            ..Default::default()
        };
        let page = client.search(&q).await?;
        let n = page.items.len();
        out.extend(page.items);
        if n == 0 || out.len() as u64 >= page.total {
            return Ok(out);
        }
    }
}

/// Where a package goes under the project's `Content/`, mount prefix included: `RockPack/Meshes/SM_Rock`.
#[derive(Debug, Default)]
struct Layout {
    /// Prepended to pack paths without a `Content/` folder (uploads often lose `Content/<Mount>/`).
    prefix: String,
}

impl Layout {
    fn infer(packages: &[&str], dependencies: &[String]) -> Self {
        let mut votes: HashMap<String, usize> = HashMap::new();
        for dep in dependencies {
            // "/Game/RockPack/Textures/T_Rock_D" -> "RockPack/Textures/T_Rock_D"
            let Some(rel) = dep.strip_prefix('/').and_then(|d| d.split_once('/')).map(|(_, r)| r) else { continue };
            for p in packages {
                if Self::content_rel(p).is_none()
                    && let Some(prefix) = rel.strip_suffix(*p)
                    && (prefix.is_empty() || prefix.ends_with('/'))
                {
                    *votes.entry(prefix.to_owned()).or_default() += 1;
                }
            }
        }
        let prefix = votes.into_iter().max_by_key(|(p, n)| (*n, p.len())).map_or_default(|(p, _)| p);
        Self { prefix }
    }

    /// The part after the last `Content/` folder, if the path has one.
    fn content_rel(path: &str) -> Option<&str> {
        let lower = path.to_ascii_lowercase();
        if lower.starts_with("content/") {
            return Some(&path[8..]);
        }
        lower.rfind("/content/").map(|i| &path[i + 9..])
    }

    /// Package path relative to `Content/`, without extension.
    fn place(&self, pack_path: &str) -> String {
        let no_ext = pack_path.rsplit_once('.').map_or(pack_path, |(s, _)| s);
        match Self::content_rel(no_ext) {
            Some(rel) => rel.to_owned(),
            None => format!("{}{no_ext}", self.prefix),
        }
    }
}

fn package_name(placed: &str) -> String {
    format!("/Game/{placed}")
}

/// Packages exported by one editor run in a big pack.
const SHARE: usize = 200;
/// Packs with up to this many packages are laid out whole, so nothing a package loads can be missed.
const WHOLE: usize = 1000;

/// A package as the pack has it, and where it goes.
struct Package<'a> {
    /// Its path in the pack.
    path: String,
    asset: &'a Asset,
    /// Whether it's the original of an asset already converted.
    original: bool,
    /// Where it goes under `Content/`, without extension.
    placed: String,
}

async fn convert_pack(client: &Client, args: &WorkerArgs, pack_id: &str, items: &[PendingPackage]) -> Result<()> {
    let assets = pack_assets(client, pack_id).await?;
    let pack_name = assets.first().map_or_else(|| pack_id.to_owned(), |a| a.pack_name.clone());
    println!("{pack_name}: {} package(s) for Unreal Editor", items.len());

    // Package paths as the pack had them: current packages, and the originals of converted assets.
    let original = |a: &Asset| a.meta.get("converted_from").and_then(|v| v.as_str()).map(str::to_owned);
    let mut found: Vec<(String, &Asset, bool)> = Vec::new();
    let mut deps: Vec<String> = Vec::new();
    // A copy made for Fortnite's editor beside the Unreal Engine one has the same packages under the same names: laid
    // out too, it would overwrite them. So it's left out (see `UefnCopies`).
    let uefn = hoard_core::UefnCopies::of(assets.iter().map(|a| a.path.as_str()));
    for a in assets.iter().filter(|a| !uefn.skips(&a.path)) {
        deps.extend(dependencies(a));
        if matches!(a.ext.as_str(), "uasset" | "umap" | "uexp" | "ubulk" | "uptnl") {
            found.push((a.path.clone(), a, false));
        } else if let Some(p) = original(a) {
            found.push((p, a, true));
        }
    }
    let paths: Vec<String> =
        found.iter().map(|(p, ..)| p.rsplit_once('.').map_or(p.as_str(), |(s, _)| s).to_owned()).collect();
    let path_refs: Vec<&str> = paths.iter().map(String::as_str).collect();
    let layout = Layout::infer(&path_refs, &deps);
    let packages: Vec<Package<'_>> = found
        .into_iter()
        .map(|(path, asset, original)| Package { placed: layout.place(&path), path, asset, original })
        .collect();

    // What's waiting, in folder order so a share's packages tend to load the same things.
    let wanted: HashSet<&str> = items.iter().map(|p| p.asset_id.as_str()).collect();
    let mut todo: Vec<usize> = (0..packages.len())
        .filter(|&i| !packages[i].original && wanted.contains(packages[i].asset.id.as_str()))
        .collect();
    todo.sort_by(|&a, &b| packages[a].placed.cmp(&packages[b].placed));
    if todo.is_empty() {
        println!("  none of them is in the pack's listing any more");
        return Ok(());
    }
    let whole = packages.len() <= WHOLE;
    let shares: Vec<&[usize]> = if whole { vec![&todo[..]] } else { todo.chunks(SHARE).collect() };

    let root = args.work_dir.clone().unwrap_or_else(std::env::temp_dir);
    tokio::fs::create_dir_all(&root).await?;
    if args.isolated {
        let root = root.clone();
        tokio::task::spawn_blocking(move || trim_cache(&root, CACHE_MAX)).await?;
    }
    // Removed when this returns, whatever happened: an editor that crashed or a disk that filled leaves nothing.
    let scratch = tempfile::Builder::new().prefix(&format!("hoard-unreal-{pack_id}-")).tempdir_in(&root)?;
    let base = scratch.path();
    tokio::fs::write(base.join(SCRIPT_NAME), EXPORT_SCRIPT).await?;
    tokio::fs::create_dir_all(base.join("project")).await?;
    tokio::fs::write(base.join(PROJECT), descriptor(&args.editor, args.project.as_deref())?.to_string()).await?;
    let mount = if layout.prefix.is_empty() { "(as uploaded)".to_owned() } else { format!("/Game/{}", layout.prefix) };
    println!("  mount {mount}");
    if !whole {
        println!("  {} share(s) of up to {SHARE}, each with what it loads", shares.len());
    }

    let mut export = Export {
        client,
        args,
        base,
        cache: cache_dir(&root),
        packages: &packages,
        classes: items.iter().map(|p| (p.asset_id.as_str(), p.class.as_deref())).collect(),
        by_package: HashMap::new(),
        out: PathBuf::new(),
        runs: 0,
        uploaded: 0,
        failed: Vec::new(),
    };
    let mut first: Option<anyhow::Error> = None;
    for (n, share) in shares.iter().enumerate() {
        // A small pack is laid out whole, so the waiting packages load with their materials, skeletons and textures;
        // a big one, a share and what it loads.
        let lay: Vec<usize> = if whole { (0..packages.len()).collect() } else { loads(&packages, share) };
        if !whole {
            println!("  share {}/{}: {} package(s), {} laid out", n + 1, shares.len(), share.len(), lay.len());
        }
        // Whatever stops a share, what it exported and couldn't stands.
        if let Err(e) = export.share(&lay, share).await {
            eprintln!("  share {}: {e:#}", n + 1);
            // A disk that's full or a server that's gone fails every share the same way.
            let stop = e.chain().any(|c| c.is::<std::io::Error>() || c.is::<reqwest::Error>());
            first.get_or_insert(e);
            if stop {
                break;
            }
        }
    }
    if args.dry_run {
        let kept = scratch.keep();
        println!("  kept {} to look at", kept.display());
        return first.map_or(Ok(()), Err);
    }

    // The server takes up to 5000 at a time; each report also finishes the pack, as far as it can be.
    for chunk in export.failed.chunks(5000) {
        let response = client
            .auth(client.http.post(client.url(&format!("/api/packs/{pack_id}/unreal/report"))))
            .json(&serde_json::json!({ "failed": chunk }))
            .send()
            .await?;
        response.error_for_status()?;
    }
    if export.failed.is_empty() && export.uploaded > 0 {
        let r =
            client.auth(client.http.post(client.url(&format!("/api/packs/{pack_id}/unreal/finish")))).send().await?;
        r.error_for_status()?;
    }
    println!("  uploaded {}, failed {}", export.uploaded, export.failed.len());
    first.map_or(Ok(()), Err)
}

/// The packages an asset loads, as `/Game/...` names.
fn dependencies(a: &Asset) -> impl Iterator<Item = String> + '_ {
    a.meta
        .get("ue_dependencies")
        .and_then(|v| v.as_array())
        .into_iter()
        .flatten()
        .filter_map(|x| x.as_str().map(str::to_owned))
}

/// `/Game/RockPack/Textures/T_Rock_D` as [`Layout::place`] puts it, in lowercase: `rockpack/textures/t_rock_d`.
fn placed_name(package: &str) -> Option<String> {
    package.strip_prefix('/').and_then(|d| d.split_once('/')).map(|(_, rel)| rel.to_ascii_lowercase())
}

/// A mesh for each skeleton the share's animations move. Unreal can't export an animation without one, and nothing the
/// animation loads names it: the skeleton's preview mesh where it has one, or else the first that uses it.
fn animated(packages: &[Package<'_>], by_name: &HashMap<String, Vec<usize>>, share: &[usize]) -> Vec<String> {
    let class = |i: usize| packages[i].asset.meta.get("ue_class").and_then(|c| c.as_str());
    let skeletons: BTreeSet<String> = share
        .iter()
        .filter(|&&i| class(i) == Some("AnimSequence"))
        .flat_map(|&i| dependencies(packages[i].asset))
        .filter_map(|d| placed_name(&d))
        .filter(|d| by_name.get(d).is_some_and(|found| found.iter().any(|&i| class(i) == Some("Skeleton"))))
        .collect();
    if skeletons.is_empty() {
        return Vec::new();
    }
    let mut meshes: HashMap<String, String> = HashMap::new();
    for (i, p) in packages.iter().enumerate().filter(|(i, _)| class(*i) == Some("SkeletalMesh")) {
        for skeleton in dependencies(packages[i].asset).filter_map(|d| placed_name(&d)) {
            let mesh = p.placed.to_ascii_lowercase();
            meshes.entry(skeleton).and_modify(|m| *m = mesh.clone().min(std::mem::take(m))).or_insert(mesh);
        }
    }
    let preview = |skeleton: &String| {
        by_name[skeleton].iter().find_map(|&i| {
            let mesh = packages[i].asset.meta.pointer("/ue_tags/PreviewSkeletalMesh")?.as_str()?;
            placed_name(mesh.split('.').next()?).filter(|m| by_name.contains_key(m))
        })
    };
    skeletons.iter().filter_map(|s| preview(s).or_else(|| meshes.get(s).cloned())).collect()
}

/// A share's packages and everything they load that the pack has, through any number of steps, with each package's
/// companion files (`.uexp`, `.ubulk`), and the meshes its animations need (see [`animated`]).
fn loads(packages: &[Package<'_>], share: &[usize]) -> Vec<usize> {
    let mut by_name: HashMap<String, Vec<usize>> = HashMap::new();
    for (i, p) in packages.iter().enumerate() {
        by_name.entry(p.placed.to_ascii_lowercase()).or_default().push(i);
    }
    let mut seen: HashSet<String> = HashSet::new();
    let mut queue: Vec<String> = share.iter().map(|&i| packages[i].placed.to_ascii_lowercase()).collect();
    queue.extend(animated(packages, &by_name, share));
    let mut out = Vec::new();
    while let Some(name) = queue.pop() {
        if !seen.insert(name.clone()) {
            continue;
        }
        let Some(found) = by_name.get(&name) else { continue };
        for &i in found {
            out.push(i);
            queue.extend(dependencies(packages[i].asset).filter_map(|d| placed_name(&d)));
        }
    }
    out.sort_unstable();
    out
}

/// The last `n` lines of the log at `path`, read from its last 64 KB.
fn last_lines(path: &Path, n: usize) -> String {
    use std::io::{Read as _, Seek as _, SeekFrom};
    let mut bytes = Vec::new();
    if let Ok(mut f) = std::fs::File::open(path) {
        let start = f.metadata().map_or(0, |m| m.len().saturating_sub(64 * 1024));
        if f.seek(SeekFrom::Start(start)).is_ok() {
            std::io::Read::take(&mut f, 64 * 1024).read_to_end(&mut bytes).ok();
        }
    }
    let text = String::from_utf8_lossy(&bytes);
    let lines: Vec<&str> = text.lines().rev().take(n).collect();
    lines.into_iter().rev().collect::<Vec<_>>().join("\n")
}

/// The most the derived data cache may hold when a pack starts; over this, it starts again empty.
const CACHE_MAX: u64 = 8 << 30;

/// The editor's derived data cache, in the scratch folder `root`. Packs share it, as it holds the engine's own shaders,
/// which take minutes to build; it goes with the scratch folder when the worker stops.
fn cache_dir(root: &Path) -> PathBuf {
    root.join("ddc")
}

/// Empty the cache if it holds more than `max`: what packs already exported left there is never used again.
fn trim_cache(root: &Path, max: u64) {
    let cache = cache_dir(root);
    if dir_size(&cache) > max
        && let Err(error) = std::fs::remove_dir_all(&cache)
    {
        eprintln!("couldn't empty {}: {error}", cache.display());
    }
}

/// Empty the editor cache packs share in `work_dir` (a managed worker's [`WorkerArgs`] folder), when no editor is
/// running: while the server waits for room, as nothing else frees what it holds. Returns the bytes freed.
pub fn empty_cache(work_dir: &Path) -> u64 {
    let cache = cache_dir(work_dir);
    let size = dir_size(&cache);
    match std::fs::remove_dir_all(&cache) {
        Ok(()) => size,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => 0,
        Err(error) => {
            eprintln!("couldn't empty {}: {error}", cache.display());
            0
        }
    }
}

fn dir_size(dir: &Path) -> u64 {
    std::fs::read_dir(dir).map_or(0, |entries| {
        entries
            .flatten()
            .map(|e| match e.metadata() {
                Ok(m) if m.is_dir() => dir_size(&e.path()),
                Ok(m) => m.len(),
                Err(_) => 0,
            })
            .sum()
    })
}

/// Keep what the editor would keep between runs out of its own folders: its derived data cache goes to `cache`
/// (`UE-LocalDataCachePath` also moves Unreal Zen's data, if it starts at all), with no shared cache and a cache graph
/// without a Zen server. On Linux and macOS its user folder (saved settings, logs) goes to `base`, which goes when the
/// pack is done.
fn isolate(cmd: &mut tokio::process::Command, base: &Path, cache: &Path) {
    cmd.arg("-ddc=NoZenLocalFallback")
        .env("UE-LocalDataCachePath", cache)
        .env("UE-SharedDataCachePath", "None")
        .env_remove("UE-ZenSharedDataCacheHost");
    if cfg!(unix) {
        std::fs::create_dir_all(base.join("home")).ok();
        cmd.env("HOME", base.join("home")).env_remove("XDG_CONFIG_HOME").env_remove("XDG_CACHE_HOME");
    }
}

/// A pack's exports, over as many shares and runs of the editor as they take.
struct Export<'a> {
    client: &'a Client,
    args: &'a WorkerArgs,
    /// Where the project is laid out.
    base: &'a Path,
    /// The derived data cache, when the editor is `isolated`.
    cache: PathBuf,
    packages: &'a [Package<'a>],
    /// Waiting asset's ID -> its class.
    classes: HashMap<&'a str, Option<&'a str>>,
    /// This share's: package name -> asset ID to replace.
    by_package: HashMap<String, String>,
    /// Where this run's exports go. Each run has its own: an editor stopped a moment ago may still hold its files.
    out: PathBuf,
    runs: usize,
    uploaded: usize,
    /// Assets the editor couldn't export.
    failed: Vec<String>,
}

/// What a run of the editor did.
struct Ran {
    end: End,
    answered: HashSet<String>,
    /// The package it was exporting when it ended.
    on: Option<String>,
    paused: bool,
    /// The last of the editor's output.
    tail: String,
}

impl Export<'_> {
    /// Lay out `lay`, and export the waiting packages in `share`.
    async fn share(&mut self, lay: &[usize], share: &[usize]) -> Result<()> {
        let content = self.base.join("project/Content");
        if content.exists() {
            tokio::fs::remove_dir_all(&content).await?;
        }
        tokio::fs::create_dir_all(&content).await?;
        let mut fetched = 0usize;
        for &i in lay {
            self.args.room()?;
            let p = &self.packages[i];
            let ext = p.path.rsplit_once('.').map_or("uasset", |(_, e)| e);
            let dest = content.join(format!("{}.{ext}", p.placed));
            if let Some(parent) = dest.parent() {
                tokio::fs::create_dir_all(parent).await?;
            }
            let what = if p.original { "original" } else { "file" };
            let url = self.client.url(&format!("/api/assets/{}/{what}", p.asset.id));
            let resp = self.client.auth(self.client.http.get(url)).send().await?;
            if resp.status() == reqwest::StatusCode::NOT_FOUND && p.original {
                continue; // the original was discarded; the editor will do without it
            }
            let bytes = resp.error_for_status()?.bytes().await?;
            tokio::fs::write(&dest, &bytes).await?;
            fetched += 1;
        }
        println!("  laid out {fetched} package(s) in {}", content.display());

        let share: Vec<(String, &str)> = share
            .iter()
            .map(|&i| (package_name(&self.packages[i].placed), self.packages[i].asset.id.as_str()))
            .collect();
        if self.args.dry_run {
            for (package, _) in &share {
                println!("  would export {package}");
            }
            return Ok(());
        }
        let mut plan = Plan::new(share.iter().map(|(p, id)| (p.as_str(), self.classes.get(id).copied().flatten())));
        self.by_package = share.into_iter().map(|(p, id)| (p, id.to_owned())).collect();
        self.run_all(&mut plan).await
    }

    async fn run_all(&mut self, plan: &mut Plan) -> Result<()> {
        let mut tail = String::new();
        while let Some((mode, packages)) = plan.next() {
            let started = Instant::now();
            let ran = self.run_editor(mode, &packages).await?;
            let how = match ran.end {
                End::Finished => "finished",
                End::Crashed => "crashed",
                End::TimedOut => "ran out of time",
                End::Paused => "stopped to free its memory",
            };
            println!("  editor {how} in {:.0}s", started.elapsed().as_secs_f32());
            if matches!(ran.end, End::Crashed | End::TimedOut) {
                match &ran.on {
                    Some(package) => eprintln!("  it was exporting {package}"),
                    None => tail = ran.tail,
                }
            }
            if let Some(package) = plan.ran(mode, ran.end, &ran.answered, ran.on.as_deref()) {
                self.fail(&package);
            }
        }
        if plan.stuck > 0 {
            bail!("the editor didn't get to {} package(s); its last lines:\n{tail}", plan.stuck);
        }
        Ok(())
    }

    /// Run the editor on some packages, uploading each export as soon as it's made.
    async fn run_editor(&mut self, mode: Mode, packages: &[String]) -> Result<Ran> {
        self.runs += 1;
        self.out = self.base.join(format!("out-{}", self.runs));
        tokio::fs::create_dir_all(&self.out).await?;
        let only = self.base.join("only.txt");
        tokio::fs::write(&only, packages.join("\n") + "\n").await?;
        let mut cmd = tokio::process::Command::new(&self.args.editor);
        cmd.arg(self.base.join(PROJECT))
            .args(["-run=pythonscript", "-unattended", "-nosplash", "-nop4", "-stdout"])
            .args(mode.flags())
            // Script arguments go through the environment: paths with spaces survive Unreal's command-line parsing.
            .env("HOARD_EXPORT_ROOT", "/Game")
            .env("HOARD_EXPORT_OUT", &self.out)
            .env("HOARD_EXPORT_ONLY", &only)
            .stdin(Stdio::null())
            .kill_on_drop(true);
        // The editor's log, which runs to many megabytes, goes to a file in the scratch, of which only the end is read.
        let log_path = self.base.join(format!("editor-{}.log", self.runs));
        let log = std::fs::File::create(&log_path)?;
        cmd.stdout(log.try_clone()?).stderr(log);
        if self.args.isolated {
            isolate(&mut cmd, self.base, &self.cache);
        }
        script_arg(&mut cmd, &self.base.join(SCRIPT_NAME));
        self.args.room()?;

        let mut journal = Journal::new(self.out.join(JOURNAL));
        let mut ran =
            Ran { end: End::TimedOut, answered: HashSet::new(), on: None, paused: false, tail: String::new() };
        let mut child = cmd.spawn().with_context(|| format!("couldn't start {}", self.args.editor.display()))?;
        let deadline = tokio::time::sleep(Duration::from_secs(self.args.timeout));
        let full = out_of_room(self.args.room);
        tokio::pin!(deadline, full);
        let stopped = loop {
            tokio::select! {
                status = child.wait() => {
                    status?;
                    // Its exit code says little: it's often 1 after a good run.
                    ran.end = if self.out.join(REPORT).is_file() { End::Finished } else { End::Crashed };
                    break None;
                }
                () = &mut deadline => break None,
                full = &mut full => break Some(full),
                () = tokio::time::sleep(Duration::from_secs(2)) => self.take_in(mode, journal.news()?, &mut ran).await,
            }
        };
        child.kill().await.ok();
        self.take_in(mode, journal.news()?, &mut ran).await;
        if ran.paused && ran.end == End::Crashed {
            ran.end = End::Paused;
        }
        if let Some(full) = stopped {
            return Err(anyhow::Error::from(full).context("stopped Unreal Editor"));
        }
        ran.tail = last_lines(&log_path, 15);
        // What a straggling editor process still holds goes with the scratch.
        tokio::fs::remove_file(&log_path).await.ok();
        tokio::fs::remove_dir_all(&self.out).await.ok();
        Ok(ran)
    }

    async fn take_in(&mut self, mode: Mode, news: Vec<Entry>, ran: &mut Ran) {
        for entry in news {
            let package = match entry {
                Entry::Started { package } => {
                    ran.on = Some(package);
                    continue;
                }
                Entry::Paused => {
                    ran.paused = true;
                    continue;
                }
                Entry::Exported { package, file, joined, .. } => {
                    if let Err(error) = self.upload(mode, &package, &file, joined).await {
                        eprintln!("  {package}: {error:#}"); // it stays waiting, for the next sweep
                    }
                    package
                }
                Entry::Failed { package, .. } | Entry::Skipped { package, .. } => {
                    self.fail(&package);
                    package
                }
            };
            ran.on = None;
            ran.answered.insert(package);
        }
    }

    async fn upload(&mut self, mode: Mode, package: &str, file: &str, joined: Option<u32>) -> Result<()> {
        let Some(id) = self.by_package.get(package) else { return Ok(()) };
        let local = self.out.join(file);
        let ext = file.rsplit_once('.').map_or("bin", |(_, x)| x).to_ascii_lowercase();
        let bytes = tokio::fs::read(&local).await.with_context(|| format!("read {}", local.display()))?;
        let mut converter = converter(&self.args.editor, self.args.project.as_deref(), mode);
        if let Some(channels) = joined {
            converter = format!("{converter}; one file made of the {channels} it exported, one for each channel");
        }
        let req = self
            .client
            .http
            .post(self.client.url(&format!("/api/assets/{id}/replace")))
            .query(&[
                ("ext", ext.as_str()),
                ("method", "editor"),
                ("keep_original", if self.args.keep_originals { "1" } else { "0" }),
                ("notes", "exported by Unreal Editor"),
                ("converter", converter.as_str()),
            ])
            .body(bytes);
        let status = self.client.auth(req).send().await?.status();
        if !status.is_success() && status != reqwest::StatusCode::CONFLICT {
            bail!("server returned {status}");
        }
        self.uploaded += 1;
        tokio::fs::remove_file(&local).await.ok();
        println!("  {package} -> .{ext}");
        Ok(())
    }

    fn fail(&mut self, package: &str) {
        eprintln!("  {package}: the editor couldn't export it");
        self.failed.extend(self.by_package.get(package).cloned());
    }
}

/// The cache may be named "latest": retain the actual engine version in permanent provenance.
fn converter(editor: &Path, project: Option<&str>, mode: Mode) -> String {
    let engine_version = editor
        .ancestors()
        .find(|p| p.file_name().is_some_and(|n| n == "Engine"))
        .and_then(|p| std::fs::read(p.join("Build/Build.version")).ok())
        .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
        .and_then(|v| {
            Some(format!(
                "{}.{}.{}",
                v.get("MajorVersion")?.as_u64()?,
                v.get("MinorVersion")?.as_u64()?,
                v.get("PatchVersion")?.as_u64()?
            ))
        })
        .unwrap_or_else(|| "unknown".into());
    let plugins = project.map_or_default(|p| format!(", with the plugins of {}", p.trim().trim_matches('"')));
    format!(
        "hoard unreal-worker {}: Unreal Engine {engine_version}; exported by {}{plugins}{}",
        env!("CARGO_PKG_VERSION"),
        editor.display(),
        if mode == Mode::Rendering { ", with rendering on" } else { "" }
    )
}

/// `-script="<path>"`, quoted the way Unreal's parser expects on each platform.
#[cfg(windows)]
fn script_arg(cmd: &mut tokio::process::Command, script: &Path) {
    // Windows hands Unreal the raw command line, so the quotes must be literal.
    cmd.raw_arg(format!("-script=\"{}\"", script.display()));
}

/// `-script="<path>"`, quoted the way Unreal's parser expects on each platform.
#[cfg(not(windows))]
fn script_arg(cmd: &mut tokio::process::Command, script: &Path) {
    // Unix launchers rebuild the command line from argv and quote values with spaces themselves.
    cmd.arg(format!("-script={}", script.display()));
}

#[cfg(test)]
mod tests {
    use super::*;

    fn asset(id: &str, path: &str, deps: &[&str]) -> Asset {
        serde_json::from_value(serde_json::json!({
            "id": id, "pack_id": "p", "pack_name": "P", "name": id, "path": path,
            "ext": path.rsplit_once('.').unwrap().1, "kind": "other", "category": null, "description": null,
            "hash": "h", "size": 1, "has_thumb": false, "meta": { "ue_dependencies": deps }, "tags": [],
            "created_at": "x", "updated_at": "x"
        }))
        .unwrap()
    }

    #[test]
    fn a_share_lays_out_what_it_loads_and_nothing_else() {
        let assets = [
            asset("mesh", "Content/Rocks/SM_Rock.uasset", &["/Game/Rocks/MI_Rock", "/Script/Engine"]),
            asset("mesh-bulk", "Content/Rocks/SM_Rock.ubulk", &[]),
            asset("mi", "Content/Rocks/MI_Rock.uasset", &["/Game/Rocks/M_Base", "/Game/Rocks/T_Rock"]),
            asset("m", "Content/Rocks/M_Base.uasset", &["/Game/Rocks/MI_Rock"]), // a loop is followed once
            asset("t", "Content/Rocks/T_Rock.uasset", &[]),
            asset("tree", "Content/Trees/SM_Tree.uasset", &["/Game/Trees/T_Bark"]),
            asset("bark", "Content/Trees/T_Bark.uasset", &[]),
        ];
        let layout = Layout::default();
        let packages: Vec<Package<'_>> = assets
            .iter()
            .map(|a| Package { path: a.path.clone(), asset: a, original: false, placed: layout.place(&a.path) })
            .collect();
        let laid: Vec<&str> = loads(&packages, &[0]).into_iter().map(|i| packages[i].asset.id.as_str()).collect();
        assert_eq!(laid, ["mesh", "mesh-bulk", "mi", "m", "t"]);
    }

    #[test]
    fn an_animation_is_laid_out_with_a_mesh_to_move() {
        let mut assets = vec![
            asset("walk", "Content/Pets/Anim_Cat_Walk.uasset", &["/Game/Pets/SK_Cat_Skeleton"]),
            asset("sit", "Content/Pets/Anim_Dog_Sit.uasset", &["/Game/Pets/SK_Dog_Skeleton"]),
            asset("cat-bones", "Content/Pets/SK_Cat_Skeleton.uasset", &[]),
            asset("dog-bones", "Content/Pets/SK_Dog_Skeleton.uasset", &[]),
            asset("cat-a", "Content/Pets/SK_Cat_A.uasset", &["/Game/Pets/SK_Cat_Skeleton"]),
            asset("cat-b", "Content/Pets/SK_Cat_B.uasset", &["/Game/Pets/SK_Cat_Skeleton", "/Game/Pets/M_Cat"]),
            asset("cat-fur", "Content/Pets/M_Cat.uasset", &[]),
            asset("dog-b", "Content/Pets/SK_Dog_B.uasset", &["/Game/Pets/SK_Dog_Skeleton"]),
            asset("dog-a", "Content/Pets/SK_Dog_A.uasset", &["/Game/Pets/SK_Dog_Skeleton"]),
        ];
        for a in &mut assets {
            let class = match a.id.as_str() {
                "walk" | "sit" => "AnimSequence",
                "cat-bones" | "dog-bones" => "Skeleton",
                "cat-fur" => "Material",
                _ => "SkeletalMesh",
            };
            a.meta["ue_class"] = class.into();
        }
        assets[2].meta["ue_tags"] = serde_json::json!({ "PreviewSkeletalMesh": "/Game/Pets/SK_Cat_B.SK_Cat_B" });
        assets[3].meta["ue_tags"] = serde_json::json!({ "PreviewSkeletalMesh": "None" });
        let layout = Layout::default();
        let packages: Vec<Package<'_>> = assets
            .iter()
            .map(|a| Package { path: a.path.clone(), asset: a, original: false, placed: layout.place(&a.path) })
            .collect();
        let laid = |share: &[usize]| -> Vec<&str> {
            loads(&packages, share).into_iter().map(|i| packages[i].asset.id.as_str()).collect()
        };
        assert_eq!(laid(&[0]), ["walk", "cat-bones", "cat-b", "cat-fur"], "the skeleton's own choice");
        assert_eq!(laid(&[1]), ["sit", "dog-bones", "dog-a"], "or the first that uses it");
        assert_eq!(laid(&[4]), ["cat-bones", "cat-a"], "a mesh needs no other");
    }

    #[test]
    fn packs_share_the_editor_cache_until_it_is_too_big() {
        let root = tempfile::tempdir().unwrap();
        let file = cache_dir(root.path()).join("0/1/x.udd");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, [0u8; 100]).unwrap();
        trim_cache(root.path(), 100);
        assert!(file.is_file());
        trim_cache(root.path(), 99);
        assert!(!cache_dir(root.path()).exists());
    }

    #[test]
    fn a_waiting_server_can_empty_the_editor_cache() {
        let root = tempfile::tempdir().unwrap();
        let file = cache_dir(root.path()).join("0/1/x.udd");
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, [0u8; 100]).unwrap();
        assert_eq!(empty_cache(root.path()), 100);
        assert!(!cache_dir(root.path()).exists());
        assert_eq!(empty_cache(root.path()), 0, "nothing left to free");
    }

    #[test]
    fn a_pack_that_failed_waits_longer_each_time() {
        assert!(held("q").is_none());
        hold("q", true);
        let first = held("q").unwrap();
        hold("q", true);
        assert!(held("q").unwrap() > first + Duration::from_mins(9));
        hold("q", false);
        assert!(held("q").is_none());
    }

    #[tokio::test]
    async fn an_unresolved_first_page_does_not_hide_later_packs() {
        use tokio::io::{AsyncReadExt as _, AsyncWriteExt as _};
        let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
        let address = listener.local_addr().unwrap();
        let server = tokio::spawn(async move {
            for (offset, count) in [(0, 500), (500, 1)] {
                let (mut stream, _) = listener.accept().await.unwrap();
                let mut request = Vec::new();
                loop {
                    let mut bytes = [0; 1024];
                    let n = stream.read(&mut bytes).await.unwrap();
                    assert!(n > 0 && request.len() < 8192);
                    request.extend_from_slice(&bytes[..n]);
                    if request.windows(4).any(|w| w == b"\r\n\r\n") {
                        break;
                    }
                }
                assert!(
                    String::from_utf8_lossy(&request)
                        .starts_with(&format!("GET /api/unreal/pending?limit=500&offset={offset} "))
                );
                let rows: Vec<_> = (offset..offset + count)
                    .map(|n| {
                        serde_json::json!({
                            "asset_id": n.to_string(), "pack_id": "p", "path": format!("{n}.uasset"),
                            "class": "StaticMesh", "reason": "export"
                        })
                    })
                    .collect();
                let body = serde_json::to_vec(&rows).unwrap();
                let header = format!(
                    "HTTP/1.1 200 OK\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n",
                    body.len()
                );
                stream.write_all(header.as_bytes()).await.unwrap();
                stream.write_all(&body).await.unwrap();
            }
        });
        let client = Client::new(&format!("http://{address}"), None).unwrap();
        let tried = (0..500).map(|n| n.to_string()).collect();
        let fresh =
            tokio::time::timeout(Duration::from_secs(10), fresh_pending(&client, &tried)).await.unwrap().unwrap();
        assert_eq!(fresh.len(), 1);
        assert_eq!(fresh[0].asset_id, "500");
        server.await.unwrap();
    }

    #[test]
    fn the_record_says_how_the_editor_ran() {
        let editor = Path::new("Engine/Binaries/Win64/UnrealEditor-Cmd.exe");
        assert!(converter(editor, Some("Kart"), Mode::Plain).ends_with(", with the plugins of Kart"));
        assert!(converter(editor, None, Mode::Rendering).ends_with(", with rendering on"));
    }

    #[test]
    fn layout_recovers_the_mount() {
        let packages = ["Textures/T_Rock_D", "Materials/MI_Rock", "Meshes/SM_Rock"];
        let deps = vec!["/Game/RockPack/Textures/T_Rock_D".to_owned(), "/Game/RockPack/Materials/MI_Rock".to_owned()];
        let layout = Layout::infer(&packages, &deps);
        assert_eq!(layout.prefix, "RockPack/");
        assert_eq!(layout.place("Meshes/SM_Rock.uasset"), "RockPack/Meshes/SM_Rock");
        // Paths that kept their Content folder are used as they are.
        assert_eq!(layout.place("Kit/Content/Kit/Meshes/SM_A.uasset"), "Kit/Meshes/SM_A");
        assert_eq!(Layout::infer(&packages, &[]).place("Meshes/SM_Rock.uasset"), "Meshes/SM_Rock");
    }
}
