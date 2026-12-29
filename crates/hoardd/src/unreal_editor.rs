//! Optional Unreal Editor installation from Epic's Linux binary downloads or explicit development images.
//! crane merges OCI layers before GNU tar selects the engine tree; no Docker daemon or socket is needed.
mod epic;
mod worker;
use std::fs::{File, OpenOptions};
use std::io::{Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use std::process::Stdio;
use std::time::{Duration, Instant};

use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use sha2::Digest;
use tokio::process::{Child, Command};

use crate::tools::{self, Slot, Status};

const REPO: &str = "ghcr.io/epicgames/unreal-engine";
pub(crate) const TREE: &str = "home/ue4/UnrealEngine";
const EDITOR: &str = "Engine/Binaries/Linux/UnrealEditor";
pub(crate) const DEFAULT_IMAGE: &str = "latest";
/// Hoard's GitHub OAuth app, for signing in to GitHub by its device flow (no secret: the device flow needs none).
pub(crate) const GITHUB_CLIENT_ID: &str = "Ov23lijmQuu0zfqGeZUn";
static SLOT: Slot<Tool> = Slot::new();
/// The last installation stopped, or wasn't started, for want of room: raising the cache limit tries it again.
static SHORT_OF_ROOM: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Unreal Editor is exporting. A pack's files come back from it in batches, each asking for the whole pack to be read
/// again; meanwhile reading all of a pack with files still waiting waits (see [`crate::db::claim_job_limited`]), or it
/// would start before the last batches came in, and run again for them: 30 minutes twice, for a pack of 300 models.
static EXPORTING: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether Unreal Editor is exporting now.
pub(crate) fn exporting() -> bool {
    EXPORTING.load(std::sync::atomic::Ordering::Relaxed)
}

/// Marks Unreal Editor exporting for as long as it's kept, however the export ends.
struct Exporting;

impl Exporting {
    fn start() -> Self {
        EXPORTING.store(true, std::sync::atomic::Ordering::Relaxed);
        Self
    }
}

impl Drop for Exporting {
    fn drop(&mut self) {
        EXPORTING.store(false, std::sync::atomic::Ordering::Relaxed);
    }
}

#[derive(Clone, Debug)]
struct Tool {
    path: PathBuf,
    version: String,
    /// The project this editor was built for, if it was built for one: exports load its plugins.
    project: Option<String>,
}

pub(crate) fn describe() -> String {
    SLOT.describe(|t| format!("Unreal Engine {} — {}", t.version, t.path.display()))
}

/// Whether Unreal Editor is being looked for or installed: its download and unpacking are in the cache's folders.
pub(crate) fn busy() -> bool {
    SLOT.busy()
}

pub(crate) fn can_download() -> bool {
    cfg!(all(target_os = "linux", target_arch = "x86_64"))
}

/// Only Epic development images; accepting arbitrary registries would also accept arbitrary executables.
pub(crate) fn image_ref(value: &str) -> Result<String> {
    let value = value.trim();
    if value == "latest" {
        return Ok(value.into());
    }
    let version = |v: &str| {
        let parts: Vec<_> = v.split('.').collect();
        (2..=3).contains(&parts.len())
            && parts.iter().all(|p| !p.is_empty() && p.len() <= 3 && p.bytes().all(|b| b.is_ascii_digit()))
            && parts[0] == "5"
    };
    if version(value) {
        return Ok(format!("{REPO}:dev-slim-{value}"));
    }
    if let Some(digest) = value.strip_prefix(&format!("{REPO}@")) {
        digest_key(digest)?;
        return Ok(value.into());
    }
    if let Some(tag) = value.strip_prefix(&format!("{REPO}:"))
        && tag.strip_prefix("dev-slim-").or_else(|| tag.strip_prefix("dev-")).is_some_and(version)
    {
        return Ok(value.into());
    }
    bail!("Use an Unreal 5 version (such as 5.8 or 5.8.0), an Epic dev/dev-slim version tag, or {REPO}@sha256:<digest>")
}

fn digest_key(digest: &str) -> Result<&str> {
    let key = digest.strip_prefix("sha256:").context("Expected a SHA-256 image digest")?;
    ensure!(
        key.len() == 64 && key.bytes().all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
        "Invalid image digest"
    );
    Ok(key)
}

/// A GitHub account with access to Epic's images, and a token of it with `read:packages`.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct Ghcr {
    pub(crate) user: String,
    pub(crate) token: String,
}

impl std::fmt::Debug for Ghcr {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Ghcr").field("user", &self.user).finish_non_exhaustive()
    }
}

fn stop_if_disabled(setting: &str, allow_download: bool) -> bool {
    if tools::is_off(setting) {
        SLOT.restart(Status::Off);
        return true;
    }
    if tools::is_auto(setting) && !allow_download {
        SLOT.restart(Status::Unavailable("Give the path to your installed Unreal Editor in Settings; automatic installation is available only in Docker".into()));
        return true;
    }
    false
}

pub(crate) fn start(state: &crate::AppState) {
    start_with_link(state, None);
}

/// Try the installation again if the last one stopped for want of room: for when there's more of it.
pub(crate) fn start_if_short_of_room(state: &crate::AppState) {
    if SHORT_OF_ROOM.swap(false, std::sync::atomic::Ordering::Relaxed) {
        start(state);
    }
}

fn start_with_link(state: &crate::AppState, download_link: Option<String>) {
    let now = state.settings.get();
    let (setting, image, ghcr) = (&now.unreal, &now.unreal_image, now.ghcr.clone());
    if stop_if_disabled(setting, tools::editor_downloads(&state.cfg)) {
        return;
    }
    let tools_dir = state.cfg.tools_dir();
    let generation = SLOT.restart(Status::Looking);
    let setting = setting.trim().to_owned();
    let image = image.to_owned();
    let project = now.unreal_project.clone();
    let state = std::sync::Arc::clone(state);
    tokio::spawn(async move {
        let canceled = || !SLOT.current(generation);
        let result = if tools::is_auto(&setting) {
            let root = tools_dir.join("unreal");
            let installed = if image.starts_with(REPO) {
                match image_ref(&image) {
                    Ok(image) => install(&root, &image, ghcr.as_ref(), generation, &canceled).await,
                    Err(e) => Err(e),
                }
            } else {
                epic::install(&state, &root, &image, generation, download_link).await
            };
            if let Ok(tool) = &installed {
                let_go_of_others(&root, &tool.path);
            }
            installed
        } else {
            probe(Path::new(&setting), &canceled).await.and_then(|tool| {
                // Say now that the project can't be read, not when a pack is exported.
                hoard_unreal::editor::descriptor(&tool.path, project.as_deref())?;
                Ok(Tool { project, ..tool })
            })
        };
        match result {
            Ok(tool) => {
                if SLOT.set(generation, Status::Ready(tool.clone())) {
                    worker::run(&state, tool, generation).await;
                }
            }
            Err(e) => {
                SHORT_OF_ROOM.store(crate::room::short_of_room(&e), std::sync::atomic::Ordering::Relaxed);
                if SLOT.set(generation, Status::Unavailable(format!("{e:#}"))) {
                    tracing::warn!(server_issue = true, error = %format!("{e:#}"), "Unreal Editor installation unavailable");
                }
            }
        }
    });
}

pub(crate) fn operations() -> Vec<crate::catalog::Operation> {
    vec![
        crate::catalog::Access::Admin
            .post("/api/admin/unreal/download", download_from_browser)
            .named(
                "download_unreal_editor",
                "Download the Linux editor using a temporary Epic ZIP link when Epic requires a browser check.",
            )
            .limit(16384)
            .for_people("a person obtains the signed download link from Epic"),
    ]
}

#[derive(Deserialize, schemars::JsonSchema)]
struct BrowserDownload {
    url: String,
}

async fn download_from_browser(
    axum::extract::State(state): axum::extract::State<crate::AppState>,
    axum::Extension(who): axum::Extension<crate::auth::Who>,
    axum::Json(body): axum::Json<BrowserDownload>,
) -> crate::error::ApiResult<http::StatusCode> {
    who.person()?;
    let link = body.url.trim();
    epic::cdn(link).map_err(|e| crate::error::AppError::bad_request(e.to_string()))?;
    let now = state.settings.get();
    if !tools::is_auto(&now.unreal)
        || !tools::editor_downloads(&state.cfg)
        || !can_download()
        || now.unreal_image.starts_with(REPO)
    {
        return Err(crate::error::AppError::bad_request(
            "Select Automatic and a Linux editor version before using an Epic download link",
        ));
    }
    // The signed URL exists only in this installation task, never in settings, logs or response bodies.
    start_with_link(&state, Some(link.to_owned()));
    Ok(http::StatusCode::ACCEPTED)
}

#[derive(Deserialize)]
struct BuildVersion {
    #[serde(rename = "MajorVersion")]
    major: u32,
    #[serde(rename = "MinorVersion")]
    minor: u32,
    #[serde(rename = "PatchVersion")]
    patch: u32,
}

async fn probe(path: &Path, canceled: &(dyn Fn() -> bool + Sync)) -> Result<Tool> {
    let name = path.file_name().and_then(|n| n.to_str()).context("Expected an editor executable path")?;
    let names =
        if cfg!(windows) { ["UnrealEditor.exe", "UnrealEditor-Cmd.exe"] } else { ["UnrealEditor", "UnrealEditor-Cmd"] };
    ensure!(names.contains(&name), "Select the native UnrealEditor or UnrealEditor-Cmd executable for this system");
    let metadata = std::fs::metadata(path).with_context(|| format!("Editor not found: {}", path.display()))?;
    ensure!(metadata.is_file(), "Editor is not a file");
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        ensure!(metadata.permissions().mode() & 0o111 != 0, "Editor is not executable");
    }
    let engine = path
        .ancestors()
        .find(|p| p.file_name().is_some_and(|n| n == "Engine"))
        .context("Expected an editor inside an Unreal Engine directory")?;
    let build: BuildVersion = serde_json::from_slice(&std::fs::read(engine.join("Build/Build.version"))?)?;
    ensure!(build.major == 5, "Expected Unreal Engine 5");
    if cfg!(target_os = "linux") {
        let mut cmd = crate::heavy::command("ldd");
        cmd.arg(path).stdin(Stdio::null());
        let output = run(&mut cmd, canceled, Duration::from_secs(60)).await.context("Cannot load Unreal Editor")?;
        let missing: Vec<_> = output.lines().filter(|line| line.contains("not found")).map(str::trim).collect();
        ensure!(
            missing.is_empty(),
            "Install the editor's missing shared libraries on the server: {}",
            missing.join(", ")
        );
    }
    Ok(Tool {
        path: path.to_owned(),
        version: format!("{}.{}.{}", build.major, build.minor, build.patch),
        project: None,
    })
}

/// Nonblocking, cross-process lock. A canceled waiter never touches another install's files.
async fn lock(path: &Path, canceled: &(dyn Fn() -> bool + Sync)) -> Result<File> {
    let file = OpenOptions::new().create(true).truncate(false).write(true).open(path)?;
    loop {
        ensure!(!canceled(), "Canceled");
        match file.try_lock() {
            Ok(()) => return Ok(file),
            Err(std::fs::TryLockError::WouldBlock) => tokio::time::sleep(Duration::from_millis(200)).await,
            Err(e) => return Err(e.into()),
        }
    }
}

fn completed(root: &Path, digest: &str) -> Result<Option<PathBuf>> {
    let install = root.join(digest_key(digest)?);
    if !install.try_exists()? {
        return Ok(None);
    }
    let expected = format!("{REPO}@{digest}");
    ensure!(
        std::fs::read_to_string(install.join(".complete")).ok().as_deref().map(str::trim) == Some(&expected),
        "Incomplete or damaged Unreal installation at {}; move it aside before retrying",
        install.display()
    );
    let editor = install.join(TREE).join(EDITOR);
    ensure!(
        editor.is_file(),
        "Cached Unreal Editor is missing: {}; move the installation aside before retrying",
        editor.display()
    );
    Ok(Some(editor))
}

fn crane(auth: Option<&Path>) -> Command {
    let mut cmd = crate::heavy::command("crane");
    cmd.stdin(Stdio::null());
    if let Some(auth) = auth {
        cmd.env("DOCKER_CONFIG", auth);
    }
    cmd
}

/// Credentials for crane, for as long as the download takes: the GitHub sign-in saved in Settings, else the token file
/// the container was given, else none (crane looks for its own, in `DOCKER_CONFIG` or `~/.docker`).
async fn login(ghcr: Option<&Ghcr>, canceled: &(dyn Fn() -> bool + Sync)) -> Result<Option<tempfile::TempDir>> {
    if let Some(ghcr) = ghcr {
        let auth = tempfile::tempdir()?;
        std::fs::write(auth.path().join("config.json"), docker_config(ghcr).to_string())?;
        return Ok(Some(auth));
    }
    let Some(token_path) = std::env::var_os("GHCR_TOKEN_FILE") else {
        return Ok(None);
    };
    let user = std::env::var("GHCR_USER").context("Set GHCR_USER when using GHCR_TOKEN_FILE")?;
    ensure!(!user.trim().is_empty(), "Set GHCR_USER when using GHCR_TOKEN_FILE");
    let auth = tempfile::tempdir()?;
    let mut cmd = crane(Some(auth.path()));
    cmd.args(["auth", "login", "ghcr.io", "-u", &user, "--password-stdin"])
        .stdin(File::open(token_path).context("Cannot open GHCR_TOKEN_FILE")?);
    // Do not return authentication command output; credentials must never enter settings or logs.
    ensure!(
        run(&mut cmd, canceled, Duration::from_secs(120)).await.is_ok(),
        "GHCR login failed; check GHCR_USER, GHCR_TOKEN_FILE and access to Epic's private Unreal repository"
    );
    Ok(Some(auth))
}

/// A Docker credentials file signing in to ghcr.io, as crane reads one.
fn docker_config(ghcr: &Ghcr) -> serde_json::Value {
    use base64::Engine as _;
    let auth = base64::engine::general_purpose::STANDARD.encode(format!("{}:{}", ghcr.user.trim(), ghcr.token.trim()));
    serde_json::json!({ "auths": { "ghcr.io": { "auth": auth } } })
}

async fn install(
    root: &Path,
    image: &str,
    ghcr: Option<&Ghcr>,
    generation: u64,
    canceled: &(dyn Fn() -> bool + Sync),
) -> Result<Tool> {
    ensure!(
        can_download(),
        "Epic's editor images are Linux x86-64 only. Run Hoard in a Linux x86-64 container, or select an installed native editor's path"
    );
    std::fs::create_dir_all(root)?;
    let root = std::fs::canonicalize(root)?;
    // Remember tag resolutions so a completed installation works offline, without credentials or crane.
    let reference = tools::hex(&sha2::Sha256::digest(image.as_bytes()));
    let _reference_lock = lock(&root.join(format!("{reference}.ref.lock")), canceled).await?;
    let ref_file = root.join(format!("{reference}.ref"));
    let pinned = image.split_once('@').map(|(_, d)| d.to_owned());
    let cached = pinned.or_else(|| std::fs::read_to_string(&ref_file).ok());
    if let Some(digest) = cached.as_deref()
        && let Some(editor) = completed(&root, digest.trim())?
    {
        return probe(&editor, canceled).await;
    }
    let auth = login(ghcr, canceled).await?;
    let auth_path = auth.as_ref().map(tempfile::TempDir::path);
    let digest = if let Some(digest) = cached {
        digest.trim().to_owned()
    } else {
        let mut cmd = crane(auth_path);
        cmd.args(["digest", "--platform", "linux/amd64", image]);
        run(&mut cmd, canceled, Duration::from_secs(300)).await.map_err(unresolved)?.trim().to_owned()
    };
    let key = digest_key(&digest)?;
    let _install_lock = lock(&root.join(format!("{key}.lock")), canceled).await?;
    let editor = if let Some(editor) = completed(&root, &digest)? {
        editor
    } else {
        ensure!(SLOT.set(generation, Status::Downloading), "Canceled");
        let activity = crate::activity::start("unreal", format!("Downloading Unreal Editor ({image})"), None);
        activity.detail("Extracting the Linux editor; this download can take tens of GB");
        let stage = tempfile::Builder::new().prefix(&format!(".install-{key}-")).tempdir_in(&root)?;
        let pinned = format!("{REPO}@{digest}");
        export(&pinned, stage.path(), auth_path, canceled).await?;
        let editor = stage.path().join(TREE).join(EDITOR);
        probe(&editor, canceled).await?;
        ensure!(!canceled(), "Canceled");
        std::fs::write(stage.path().join(".complete"), &pinned)?;
        let install = root.join(key);
        std::fs::rename(stage.path(), &install)?;
        install.join(TREE).join(EDITOR)
    };
    // Publish the reference only after the editor and completion marker have been validated.
    let tool = probe(&editor, canceled).await?;
    ensure!(!canceled(), "Canceled");
    let mut file = tempfile::NamedTempFile::new_in(&root)?;
    std::io::Write::write_all(&mut file, digest.as_bytes())?;
    file.persist(&ref_file)?;
    Ok(tool)
}

/// Remove the editors installed in `root` other than the one at `editor`: tens of GB each, they stayed for good once
/// another version was chosen. Only finished installations (with their completion marker) go, on a thread of their
/// own, as removing one takes a while.
fn let_go_of_others(root: &Path, editor: &Path) {
    // Both as the installer names them (it resolves links in the root), so the editor in use is told apart.
    let (Ok(root), Ok(editor)) = (std::fs::canonicalize(root), std::fs::canonicalize(editor)) else { return };
    let Ok(entries) = std::fs::read_dir(&root) else { return };
    let others: Vec<PathBuf> = entries
        .flatten()
        .map(|e| e.path())
        .filter(|dir| !editor.starts_with(dir) && dir.is_dir())
        .filter(|dir| dir.join(".complete").is_file() || dir.join(".complete.json").is_file())
        .collect();
    if others.is_empty() {
        return;
    }
    std::thread::spawn(move || {
        for dir in others {
            let size = crate::maintenance::dir_size(&dir);
            match std::fs::remove_dir_all(&dir) {
                Ok(()) => {
                    tracing::info!(path = %dir.display(), gb = size >> 30, "removed an Unreal Editor no longer used");
                }
                Err(error) => {
                    tracing::warn!(path = %dir.display(), %error, "could not remove an Unreal Editor no longer used");
                }
            }
        }
    });
}

/// Why an Unreal image couldn't be looked up, in terms of what to do about it. Epic's images are private: most often
/// the server has no GitHub sign-in for ghcr.io at all, or has one that Epic hasn't let in.
fn unresolved(e: anyhow::Error) -> anyhow::Error {
    let said = format!("{e:#}");
    let has = |words: &[&str]| words.iter().any(|w| said.contains(w));
    let missing = e
        .chain()
        .any(|c| c.downcast_ref::<std::io::Error>().is_some_and(|io| io.kind() == std::io::ErrorKind::NotFound));
    let what = if missing {
        "Can't run crane, which downloads Unreal Editor (it comes with Hoard's Docker image)"
    } else if has(&["No matching credentials", "UNAUTHORIZED", "authentication required"]) {
        "Hoard downloads Unreal Editor from Epic's private images on GitHub (ghcr.io), and GitHub wants a sign-in for them that this server doesn't have. Link your GitHub account to your Epic Games account, then choose Connect GitHub under Unreal Editor in Settings → Tools (or enter a token with read:packages there)"
    } else if has(&["DENIED", "denied", "403"]) {
        "GitHub turned down the sign-in for Epic's Unreal Editor images: the GitHub account needs to be linked to an Epic Games account, with the EpicGames organization's invitation accepted, and its token needs read:packages"
    } else if has(&["MANIFEST_UNKNOWN", "manifest unknown", "NAME_UNKNOWN"]) {
        "Epic has no Unreal Editor image by that version; try another (such as 5.8)"
    } else {
        "Can't look up Epic's Unreal Editor image"
    };
    e.context(what)
}

/// Stream the merged filesystem straight into tar, without an image-sized temporary archive.
async fn export(image: &str, stage: &Path, auth: Option<&Path>, canceled: &(dyn Fn() -> bool + Sync)) -> Result<()> {
    let mut cmd = crane(auth);
    cmd.args(["export", "--platform", "linux/amd64", image, "-"]);
    extract(&mut cmd, stage, canceled).await
}

async fn extract(cmd: &mut Command, stage: &Path, canceled: &(dyn Fn() -> bool + Sync)) -> Result<()> {
    // Extracting stops at the cache's limit, or when a disk is nearly full (see `room`), saying so.
    let full: std::sync::Mutex<Option<std::io::Error>> = std::sync::Mutex::new(None);
    let mut log = tempfile::tempfile()?;
    cmd.stdin(Stdio::null()).stdout(Stdio::piped()).stderr(log.try_clone()?);
    let mut producer = cmd.spawn().context("Install crane to download Unreal Editor")?;
    let result = async {
        let stream: Stdio = producer.stdout.take().context("Missing crane output")?.try_into()?;
        let mut tar = crate::heavy::command("tar");
        tar.args(["--extract", "--file=-", "--no-same-owner", "--directory"])
            .arg(stage)
            // Handles the optional leading ./ emitted by some tar producers.
            .args(["--wildcards", "--no-anchored", "home/ue4/UnrealEngine/*"])
            .stdin(stream)
            .stdout(Stdio::null())
            .stderr(log.try_clone()?);
        let mut consumer = tar.spawn().context("GNU tar is required to extract Unreal Editor")?;
        let canceled_or_full = || {
            if let Err(e) = crate::room::check() {
                *full.lock().unwrap_or_else(std::sync::PoisonError::into_inner) = Some(e);
                return true;
            }
            canceled()
        };
        let outcome =
            wait_children(&mut [&mut producer, &mut consumer], &canceled_or_full, Duration::from_hours(24)).await;
        if outcome.is_err() {
            consumer.kill().await.ok();
        }
        outcome
    }
    .await;
    if result.is_err() {
        producer.kill().await.ok();
    }
    if let Some(full) = full.into_inner().unwrap_or_else(std::sync::PoisonError::into_inner) {
        return Err(anyhow::Error::from(full).context("Stopped extracting Unreal Editor"));
    }
    result.with_context(|| format!("Could not extract Unreal Editor: {}", tail(&mut log).unwrap_or_default()))
}

async fn wait_children(
    children: &mut [&mut Child],
    canceled: &(dyn Fn() -> bool + Sync),
    timeout: Duration,
) -> Result<()> {
    let start = Instant::now();
    loop {
        ensure!(!canceled(), "Canceled");
        ensure!(start.elapsed() < timeout, "Operation timed out");
        let mut done = true;
        for child in children.iter_mut() {
            match child.try_wait()? {
                Some(status) => ensure!(status.success(), "Process exited with {status}"),
                None => done = false,
            }
        }
        if done {
            return Ok(());
        }
        tokio::time::sleep(Duration::from_millis(200)).await;
    }
}

/// Bounded diagnostics: outputs go to anonymous files, never an unbounded in-memory pipe.
async fn run(cmd: &mut Command, canceled: &(dyn Fn() -> bool + Sync), timeout: Duration) -> Result<String> {
    let mut output = tempfile::tempfile()?;
    let mut error = tempfile::tempfile()?;
    let mut child = cmd.stdout(output.try_clone()?).stderr(error.try_clone()?).spawn()?;
    let result = wait_children(&mut [&mut child], canceled, timeout).await;
    if result.is_err() {
        child.kill().await.ok();
    }
    result.with_context(|| tail(&mut error).unwrap_or_default())?;
    ensure!(output.metadata()?.len() <= 1024 * 1024, "Unexpectedly large command output");
    output.seek(SeekFrom::Start(0))?;
    let mut bytes = Vec::new();
    output.take(1024 * 1024).read_to_end(&mut bytes)?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

fn tail(file: &mut File) -> Result<String> {
    let length = file.metadata()?.len();
    file.seek(SeekFrom::Start(length.saturating_sub(8192)))?;
    let mut bytes = Vec::new();
    file.take(8192).read_to_end(&mut bytes)?;
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_lookup_that_failed_says_what_to_do() {
        let why = |crane: &str| format!("{:#}", unresolved(anyhow::anyhow!("{crane}")));
        let signed_out = why(
            "No matching credentials were found for \"ghcr.io\"
Error: GET https://ghcr.io/token?scope=repository:              UNAUTHORIZED: authentication required : Process exited with exit status: 1",
        );
        assert!(signed_out.starts_with("Hoard downloads Unreal Editor from Epic's private images"), "{signed_out}");
        assert!(signed_out.contains("read:packages") && !signed_out.contains("install crane"), "{signed_out}");
        assert!(why("DENIED: requested access to the resource is denied").contains("needs to be linked to an"));
        assert!(why("MANIFEST_UNKNOWN: manifest unknown").contains("no Unreal Editor image by that version"));
        let gone = format!("{:#}", unresolved(std::io::Error::from(std::io::ErrorKind::NotFound).into()));
        assert!(gone.starts_with("Can't run crane"), "{gone}");
        assert!(why("connection reset").starts_with("Can't look up"));
    }

    #[test]
    fn a_saved_sign_in_is_handed_to_crane_as_docker_credentials() {
        use base64::Engine as _;
        let ghcr = Ghcr {
            user: " octocat ".into(),
            token: "ghp_secret
"
            .into(),
        };
        let config = docker_config(&ghcr);
        let auth = config["auths"]["ghcr.io"]["auth"].as_str().unwrap();
        let plain = base64::engine::general_purpose::STANDARD.decode(auth).unwrap();
        assert_eq!(plain, b"octocat:ghp_secret");
        // Never in a log.
        assert!(!format!("{ghcr:?}").contains("ghp_secret"));
    }

    #[test]
    fn image_inputs_are_epic_development_versions_or_digests() {
        assert_eq!(image_ref("latest").unwrap(), "latest");
        assert_eq!(image_ref("5.8").unwrap(), format!("{REPO}:dev-slim-5.8"));
        assert_eq!(image_ref(" 5.8.1 ").unwrap(), format!("{REPO}:dev-slim-5.8.1"));
        for image in [format!("{REPO}:dev-5.8.0"), format!("{REPO}@sha256:{}", "a".repeat(64))] {
            assert_eq!(image_ref(&image).unwrap(), image);
        }
        for image in [
            "",
            "5.8/../../tmp",
            "5.8;id",
            "4.27",
            "evil.example/dev-slim-5.8",
            "ghcr.io/epicgames/unreal-engine:runtime-5.8",
            "ghcr.io/epicgames/unreal-engine@sha256:abc",
        ] {
            assert!(image_ref(image).is_err(), "{image}");
        }
    }

    #[test]
    fn cache_requires_matching_marker_and_editor() {
        let root = tempfile::tempdir().unwrap();
        let digest = format!("sha256:{}", "a".repeat(64));
        assert!(completed(root.path(), &digest).unwrap().is_none());
        let install = root.path().join(digest_key(&digest).unwrap());
        std::fs::create_dir_all(install.join(TREE).join("Engine/Binaries/Linux")).unwrap();
        assert!(completed(root.path(), &digest).is_err());
        std::fs::write(install.join(".complete"), format!("{REPO}@{digest}")).unwrap();
        assert!(completed(root.path(), &digest).is_err());
        std::fs::write(install.join(TREE).join(EDITOR), b"editor").unwrap();
        assert!(completed(root.path(), &digest).unwrap().is_some());
        std::fs::write(install.join(".complete"), "wrong image").unwrap();
        assert!(completed(root.path(), &digest).is_err());
        assert!(completed(root.path(), "sha256:../../outside").is_err());
    }

    #[tokio::test]
    async fn lock_waiter_can_cancel_and_lock_releases_on_drop() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("install.lock");
        let first = lock(&path, &|| false).await.unwrap();
        let start = Instant::now();
        assert!(lock(&path, &|| start.elapsed() > Duration::from_millis(100)).await.is_err());
        drop(first);
        assert!(lock(&path, &|| false).await.is_ok());
    }

    #[test]
    fn desktop_auto_never_starts_a_download() {
        assert!(stop_if_disabled("auto", false));
        assert!(describe().contains("only in Docker"));
        assert!(stop_if_disabled("off", false));
        assert_eq!(describe(), "off");
    }

    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn merged_tar_keeps_only_engine_tree_and_executable_permissions() {
        use std::os::unix::fs::PermissionsExt;
        for prefix in ["", "./"] {
            let root = tempfile::tempdir().unwrap();
            let archive = root.path().join("image.tar");
            let mut builder = tar::Builder::new(File::create(&archive).unwrap());
            for (name, bytes) in [
                (format!("{prefix}{TREE}/{EDITOR}"), b"editor".as_slice()),
                (format!("{prefix}{TREE}/Engine/Content/test.txt"), b"content".as_slice()),
                (format!("{prefix}etc/should-not-extract"), b"other".as_slice()),
            ] {
                let mut h = tar::Header::new_gnu();
                // Set the raw name so the fixture actually retains the optional ./ prefix.
                h.as_mut_bytes()[..name.len()].copy_from_slice(name.as_bytes());
                h.set_mode(0o755);
                h.set_size(bytes.len() as u64);
                h.set_cksum();
                builder.append(&h, bytes).unwrap();
            }
            builder.finish().unwrap();
            drop(builder);
            let stage = root.path().join("stage");
            std::fs::create_dir(&stage).unwrap();
            let mut cmd = crate::heavy::command("cat");
            cmd.arg(&archive);
            extract(&mut cmd, &stage, &|| false).await.unwrap();
            let exe = stage.join(TREE).join(EDITOR);
            assert_eq!(std::fs::read(&exe).unwrap(), b"editor");
            assert_ne!(std::fs::metadata(exe).unwrap().permissions().mode() & 0o111, 0);
            assert!(stage.join(TREE).join("Engine/Content/test.txt").is_file());
            assert!(!stage.join("etc").exists());
        }
    }

    #[cfg(target_os = "linux")]
    #[tokio::test]
    async fn extraction_failure_and_cancellation_never_publish_completion() {
        let stage = tempfile::tempdir().unwrap();
        let mut failed = crate::heavy::command("false");
        assert!(extract(&mut failed, stage.path(), &|| false).await.is_err());
        let started = Instant::now();
        let mut sleeping = crate::heavy::command("sleep");
        sleeping.arg("60");
        assert!(
            extract(&mut sleeping, stage.path(), &|| started.elapsed() > Duration::from_millis(100)).await.is_err()
        );
        assert!(started.elapsed() < Duration::from_secs(5));
        assert!(!stage.path().join(".complete").exists());
    }
}
