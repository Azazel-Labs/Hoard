//! `hoard unreal-worker`: converts the Unreal packages a Hoard server can't convert by itself (meshes, animations,
//! textures imported uncompressed, which Unreal stores Oodle-compressed) by running Unreal Editor headless on this
//! machine.
//!
//! For each pack with waiting packages it rebuilds a throwaway project, putting every package back at the
//! `/Game/...` path its references expect, runs the bundled export script, uploads the FBX/PNG/WAV results as
//! replacements as they're made, and asks the server to re-analyze the pack. If the editor crashes, it's started again
//! for the rest.
#![expect(clippy::print_stdout, reason = "the CLI worker reports its progress; the managed worker shares that output")]

use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::Duration;

use anyhow::{Context, Result, bail};
use hoard_core::{Asset, PendingPackage, SearchQuery};

use crate::Client;

mod runs;
use runs::{End, Entry, Journal, Mode, Plan};

/// The editor-side export script, shipped inside the binary.
const EXPORT_SCRIPT: &str = include_str!("../../../tools/unreal_export.py");
const SCRIPT_NAME: &str = "hoard_unreal_export.py";

#[derive(Debug, Clone, clap::Args)]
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
                if failures > 0 {
                    bail!("{failures} pack export(s) failed; see the editor output for details");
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
            if let Err(e) = convert_pack(client, args, pack_id, items).await {
                failures += 1;
                eprintln!("pack {pack_id}: {e:#}");
            }
        }
    }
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

async fn convert_pack(client: &Client, args: &WorkerArgs, pack_id: &str, items: &[PendingPackage]) -> Result<()> {
    let assets = pack_assets(client, pack_id).await?;
    let pack_name = assets.first().map_or_else(|| pack_id.to_owned(), |a| a.pack_name.clone());
    println!("{pack_name}: {} package(s) for Unreal Editor", items.len());

    // Package paths as the pack had them: current packages, and the originals of converted assets.
    let original = |a: &Asset| a.meta.get("converted_from").and_then(|v| v.as_str()).map(str::to_owned);
    let mut packages: Vec<(String, &Asset, bool)> = Vec::new(); // (pack path, asset, is the original of a conversion)
    let mut deps: Vec<String> = Vec::new();
    for a in &assets {
        if let Some(d) = a.meta.get("ue_dependencies").and_then(|v| v.as_array()) {
            deps.extend(d.iter().filter_map(|x| x.as_str().map(str::to_owned)));
        }
        if matches!(a.ext.as_str(), "uasset" | "umap" | "uexp" | "ubulk" | "uptnl") {
            packages.push((a.path.clone(), a, false));
        } else if let Some(p) = original(a) {
            packages.push((p, a, true));
        }
    }
    let paths: Vec<String> =
        packages.iter().map(|(p, ..)| p.rsplit_once('.').map_or(p.as_str(), |(s, _)| s).to_owned()).collect();
    let path_refs: Vec<&str> = paths.iter().map(String::as_str).collect();
    let layout = Layout::infer(&path_refs, &deps);

    let base = args.work_dir.clone().unwrap_or_else(std::env::temp_dir).join(format!("hoard-unreal-{pack_id}"));
    if base.exists() {
        tokio::fs::remove_dir_all(&base).await?;
    }
    let content = base.join("project/Content");
    tokio::fs::create_dir_all(&content).await?;

    // Lay out every package we can get, so the waiting ones load with their materials, skeletons and textures.
    let wanted: HashMap<&str, Option<&str>> = items.iter().map(|p| (p.asset_id.as_str(), p.class.as_deref())).collect();
    let mut by_package: BTreeMap<String, String> = BTreeMap::new(); // package name -> asset id to replace
    let mut fetched = 0usize;
    for (path, asset, is_original) in &packages {
        let placed = layout.place(path);
        let ext = path.rsplit_once('.').map_or("uasset", |(_, e)| e);
        let dest = content.join(format!("{placed}.{ext}"));
        if let Some(parent) = dest.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        let url = if *is_original {
            format!("/api/assets/{}/original", asset.id)
        } else {
            format!("/api/assets/{}/file", asset.id)
        };
        let resp = client.auth(client.http.get(client.url(&url))).send().await?;
        if resp.status() == reqwest::StatusCode::NOT_FOUND && *is_original {
            continue; // the original was discarded; the editor will do without it
        }
        let bytes = resp.error_for_status()?.bytes().await?;
        tokio::fs::write(&dest, &bytes).await?;
        fetched += 1;
        if wanted.contains_key(asset.id.as_str()) && !is_original {
            by_package.insert(package_name(&placed), asset.id.clone());
        }
    }
    tokio::fs::write(base.join(SCRIPT_NAME), EXPORT_SCRIPT).await?;
    let project = base.join("project/HoardWorker.uproject");
    tokio::fs::write(&project, descriptor(&args.editor, args.project.as_deref())?.to_string()).await?;
    let mount = if layout.prefix.is_empty() { "(as uploaded)".to_owned() } else { format!("/Game/{}", layout.prefix) };
    println!("  laid out {fetched} package(s) in {} (mount {mount})", content.display());
    if args.dry_run {
        for p in by_package.keys() {
            println!("  would export {p}");
        }
        return Ok(());
    }

    let mut plan = Plan::new(by_package.iter().map(|(p, id)| (p.as_str(), wanted.get(id.as_str()).copied().flatten())));
    let mut export = Export {
        client,
        args,
        base: &base,
        out: base.join("out"),
        runs: 0,
        by_package: &by_package,
        uploaded: 0,
        failed: Vec::new(),
    };
    let ran = export.run_all(&mut plan).await;
    // Whatever stopped it, what was found out stands.
    export.report(pack_id).await?;
    println!("  uploaded {}, failed {}", export.uploaded, export.failed.len());
    ran?;
    tokio::fs::remove_dir_all(&base).await.ok();
    Ok(())
}

/// A pack's exports, over as many runs of the editor as they take.
struct Export<'a> {
    client: &'a Client,
    args: &'a WorkerArgs,
    /// Where the project is laid out.
    base: &'a Path,
    /// Where this run's exports go. Each run has its own: an editor stopped a moment ago may still hold its files.
    out: PathBuf,
    runs: usize,
    /// Package name -> asset ID to replace.
    by_package: &'a BTreeMap<String, String>,
    uploaded: usize,
    /// Asset IDs.
    failed: Vec<String>,
}

/// What a run of the editor did.
struct Ran {
    end: End,
    answered: HashSet<String>,
    /// The package it was exporting when it ended.
    on: Option<String>,
    /// The last of the editor's output.
    tail: String,
}

impl Export<'_> {
    async fn run_all(&mut self, plan: &mut Plan) -> Result<()> {
        let mut tail = String::new();
        while let Some((mode, packages)) = plan.next() {
            let started = std::time::Instant::now();
            let ran = self.run_editor(mode, &packages).await?;
            let how = match ran.end {
                End::Finished => "finished",
                End::Crashed => "crashed",
                End::TimedOut => "ran out of time",
            };
            println!("  editor {how} in {:.0}s", started.elapsed().as_secs_f32());
            if ran.end != End::Finished {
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
        let report = self.out.join("hoard-export.json");
        let only = self.base.join("only.txt");
        tokio::fs::write(&only, packages.join("\n") + "\n").await?;
        let mut cmd = tokio::process::Command::new(&self.args.editor);
        cmd.arg(self.base.join("project/HoardWorker.uproject"))
            .args(["-run=pythonscript", "-unattended", "-nosplash", "-nop4", "-stdout"])
            .args(mode.flags())
            // Script arguments go through the environment: paths with spaces survive Unreal's command-line parsing.
            .env("HOARD_EXPORT_ROOT", "/Game")
            .env("HOARD_EXPORT_OUT", &self.out)
            .env("HOARD_EXPORT_ONLY", &only)
            .stdin(Stdio::null())
            .kill_on_drop(true);
        script_arg(&mut cmd, &self.base.join(SCRIPT_NAME));

        let mut journal = Journal::new(self.out.join("hoard-journal.jsonl"));
        let mut ran = Ran { end: End::TimedOut, answered: HashSet::new(), on: None, tail: String::new() };
        {
            let deadline = tokio::time::sleep(Duration::from_secs(self.args.timeout));
            let editor = cmd.output();
            tokio::pin!(deadline, editor);
            loop {
                tokio::select! {
                    output = &mut editor => {
                        let output = output.with_context(|| format!("couldn't start {}", self.args.editor.display()))?;
                        // Its exit code says little: it's often 1 after a good run.
                        ran.end = if report.is_file() { End::Finished } else { End::Crashed };
                        let text = String::from_utf8_lossy(&output.stdout);
                        let last: Vec<&str> = text.lines().rev().take(15).collect();
                        ran.tail = last.into_iter().rev().collect::<Vec<_>>().join("\n");
                        break;
                    }
                    () = &mut deadline => break,
                    () = tokio::time::sleep(Duration::from_secs(2)) => self.take_in(mode, journal.news()?, &mut ran).await,
                }
            }
        }
        self.take_in(mode, journal.news()?, &mut ran).await;
        Ok(ran)
    }

    async fn take_in(&mut self, mode: Mode, news: Vec<Entry>, ran: &mut Ran) {
        for entry in news {
            let package = match entry {
                Entry::Started { package } => {
                    ran.on = Some(package);
                    continue;
                }
                Entry::Exported { package, file } => {
                    if let Err(error) = self.upload(mode, &package, &file).await {
                        eprintln!("  {package}: {error:#}"); // it stays waiting, for the next sweep
                    }
                    package
                }
                Entry::Failed { package } | Entry::Skipped { package } => {
                    self.fail(&package);
                    package
                }
            };
            ran.on = None;
            ran.answered.insert(package);
        }
    }

    async fn upload(&mut self, mode: Mode, package: &str, file: &str) -> Result<()> {
        let Some(id) = self.by_package.get(package) else { return Ok(()) };
        let local = self.out.join(file);
        let ext = file.rsplit_once('.').map_or("bin", |(_, x)| x).to_ascii_lowercase();
        let bytes = tokio::fs::read(&local).await.with_context(|| format!("read {}", local.display()))?;
        let converter = converter(&self.args.editor, self.args.project.as_deref(), mode);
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
        println!("  {package} -> .{ext}");
        Ok(())
    }

    fn fail(&mut self, package: &str) {
        eprintln!("  {package}: the editor couldn't export it");
        self.failed.extend(self.by_package.get(package).cloned());
    }

    /// Tell the server what couldn't be exported, and to read what was.
    async fn report(&self, pack_id: &str) -> Result<()> {
        let url = |what: &str| self.client.url(&format!("/api/packs/{pack_id}/unreal/{what}"));
        let request = if !self.failed.is_empty() {
            self.client.http.post(url("report")).json(&serde_json::json!({ "failed": self.failed }))
        } else if self.uploaded > 0 {
            self.client.http.post(url("finish"))
        } else {
            return Ok(());
        };
        self.client.auth(request).send().await?.error_for_status()?;
        Ok(())
    }
}

/// The `.uproject` that `project` names: a path to one, or the name of a project beside the engine (in the engine's
/// root, or a folder its `.uprojectdirs` files list), as Unreal's own command line takes it.
fn find_project(editor: &Path, project: &str) -> Result<PathBuf> {
    // Explorer's "Copy as path" puts quotes around it.
    let project = project.trim().trim_matches('"');
    let path = Path::new(project);
    if path.extension().is_some_and(|e| e.eq_ignore_ascii_case("uproject")) {
        if !path.is_absolute() || !path.is_file() {
            bail!("Unreal project not found: {project} (give its full path)");
        }
        return Ok(path.to_owned());
    }
    if project.is_empty() || project.contains(['/', '\\', ':']) || project.starts_with('.') {
        bail!("Give the Unreal project's .uproject file, or just its name if it's beside the engine");
    }
    let root = editor
        .ancestors()
        .find(|p| p.file_name().is_some_and(|n| n == "Engine"))
        .and_then(Path::parent)
        .context("Expected an editor inside an Unreal Engine directory")?;
    let mut dirs = vec![root.to_owned()];
    for entry in std::fs::read_dir(root)?.flatten() {
        if entry.path().extension().is_some_and(|e| e == "uprojectdirs") {
            let list = std::fs::read_to_string(entry.path())?;
            let lines = list.lines().map(str::trim).filter(|l| !l.is_empty() && !l.starts_with(';'));
            dirs.extend(lines.map(|l| root.join(l)));
        }
    }
    dirs.iter()
        .map(|d| d.join(project).join(format!("{project}.uproject")))
        .find(|p| p.is_file())
        .with_context(|| format!("No Unreal project named {project} beside {}", root.join("Engine").display()))
}

/// The throwaway project's `.uproject`. An editor built for one project has only the plugins that project uses, so
/// given that project, its choices of plugins are taken over: others would stop the editor as it starts. Its own code
/// and plugins stay behind (optional plugins that aren't found are passed over), so nothing of the game runs.
pub fn descriptor(editor: &Path, project: Option<&str>) -> Result<serde_json::Value> {
    use serde_json::{Value, json};
    let mut plugins = Vec::new();
    let mut out = json!({ "FileVersion": 3, "EngineAssociation": "" });
    if let Some(project) = project {
        let path = find_project(editor, project)?;
        let text = std::fs::read_to_string(&path).with_context(|| format!("Can't read {}", path.display()))?;
        let theirs: Value = serde_json::from_str(text.trim_start_matches('\u{feff}'))
            .with_context(|| format!("Can't read {} as an Unreal project", path.display()))?;
        if let Some(only_listed) = theirs.get("DisableEnginePluginsByDefault") {
            out["DisableEnginePluginsByDefault"] = only_listed.clone();
        }
        plugins = theirs.get("Plugins").and_then(Value::as_array).cloned().unwrap_or_default();
        plugins.retain(|p| p.get("Name").and_then(Value::as_str).is_some_and(|n| n != "PythonScriptPlugin"));
        for plugin in &mut plugins {
            if plugin.get("Enabled").and_then(Value::as_bool) == Some(true) {
                plugin["Optional"] = json!(true);
            }
        }
    }
    plugins.push(json!({ "Name": "PythonScriptPlugin", "Enabled": true }));
    out["Plugins"] = Value::Array(plugins);
    Ok(out)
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
    fn a_project_lends_its_plugins_but_not_its_code() {
        let root = tempfile::tempdir().unwrap();
        let editor = root.path().join("Engine/Binaries/Win64/UnrealEditor-Cmd.exe");
        let game = root.path().join("Games/Kart/Kart.uproject");
        std::fs::create_dir_all(editor.parent().unwrap()).unwrap();
        std::fs::create_dir_all(game.parent().unwrap()).unwrap();
        std::fs::write(root.path().join("Default.uprojectdirs"), "; where projects are\n./\nGames/\n").unwrap();
        std::fs::write(
            &game,
            "\u{feff}{ \"FileVersion\": 3, \"Modules\": [ { \"Name\": \"KartGame\" } ],
                \"DisableEnginePluginsByDefault\": true, \"AdditionalPluginDirectories\": [ \"../Shared\" ],
                \"Plugins\": [ { \"Name\": \"Water\", \"Enabled\": true, \"TargetAllowList\": [ \"Editor\" ] },
                    { \"Name\": \"ResonanceAudio\", \"Enabled\": false },
                    { \"Name\": \"PythonScriptPlugin\", \"Enabled\": false } ] }",
        )
        .unwrap();
        let quoted = format!("\"{}\"", game.display());
        for project in ["Kart", " Kart ", quoted.as_str()] {
            assert_eq!(
                descriptor(&editor, Some(project)).unwrap(),
                serde_json::json!({
                    "FileVersion": 3, "EngineAssociation": "", "DisableEnginePluginsByDefault": true,
                    "Plugins": [
                        { "Name": "Water", "Enabled": true, "TargetAllowList": ["Editor"], "Optional": true },
                        { "Name": "ResonanceAudio", "Enabled": false },
                        { "Name": "PythonScriptPlugin", "Enabled": true },
                    ],
                })
            );
        }
        for wrong in ["", "Boat", "../Kart", "Kart.uproject"] {
            assert!(descriptor(&editor, Some(wrong)).is_err(), "{wrong}");
        }
        let plain = descriptor(&editor, None).unwrap();
        assert_eq!(plain["Plugins"], serde_json::json!([{ "Name": "PythonScriptPlugin", "Enabled": true }]));
        assert!(converter(&editor, Some("Kart"), Mode::Plain).ends_with(", with the plugins of Kart"));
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
