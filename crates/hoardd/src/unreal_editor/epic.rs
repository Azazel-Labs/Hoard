//! Epic's Linux installed builds, using the account already connected for Fab.
//! Website cookies and signed download URLs stay in memory; diagnostics never include them.
use super::{EDITOR, SLOT, Tool, can_download, image_ref, lock, probe};
use crate::tools::{self, Status};
use anyhow::{Context, Result, bail, ensure};
use serde::Deserialize;
use serde_json::Value;
use sha2::Digest;
use std::fs::{File, OpenOptions};
use std::io::Read;
use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::Duration;
use tokio::io::AsyncWriteExt as _;

const SITE: &str = "https://www.unrealengine.com";
const MAX_ZIP: u64 = 100 * 1024 * 1024 * 1024;

#[derive(Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
struct Blob {
    name: String,
    #[serde(alias = "url")]
    download_url: String,
    #[serde(default)]
    size: u64,
}

fn version(name: &str) -> Option<(u32, u32, u32)> {
    let value = name.strip_prefix("Linux_Unreal_Engine_")?.strip_suffix(".zip")?;
    let parts: Vec<u32> = value.split('.').map(str::parse).collect::<Result<_, _>>().ok()?;
    match parts.as_slice() {
        [5, minor, patch] => Some((5, *minor, *patch)),
        _ => None,
    }
}

fn choose(blobs: Vec<Blob>, requested: &str) -> Result<Blob> {
    let wanted: Vec<u32> = if requested == "latest" {
        vec![]
    } else {
        requested.split('.').map(str::parse).collect::<Result<_, _>>().context("Use latest or an Unreal 5 version")?
    };
    ensure!(
        wanted.is_empty() || ((2..=3).contains(&wanted.len()) && wanted[0] == 5),
        "Use latest or an Unreal 5 version"
    );
    blobs.into_iter().filter(|b| version(&b.name).is_some_and(|(a,b,c)| [a,b,c].starts_with(&wanted)))
        .max_by_key(|b| version(&b.name)).context("Epic did not offer this Linux editor version; use latest or choose a version listed on Epic's Linux download page")
}

pub(super) fn cdn(value: &str) -> Result<reqwest::Url> {
    let url = reqwest::Url::parse(value).map_err(|_| anyhow::anyhow!("Invalid Epic download address"))?;
    let host = url.host_str().unwrap_or_default();
    ensure!(
        url.scheme() == "https"
            && url.username().is_empty()
            && url.password().is_none()
            && url.port().is_none()
            && (host == "ucs-blob-store.s3-accelerate.amazonaws.com"
                || host == "ucs-blob-store.s3.amazonaws.com"
                || host.ends_with(".epicgamescdn.com")
                || host.ends_with(".epicgames.com")
                || host.ends_with(".unrealengine.com")),
        "Unexpected Epic download host"
    );
    Ok(url)
}

fn browser_blob(link: String) -> Result<Blob> {
    let url = cdn(&link)?;
    // Epic's opaque blob paths carry the archive name in the signed Content-Disposition parameter.
    let names = regex::Regex::new(r"Linux_Unreal_Engine_[0-9]+\.[0-9]+\.[0-9]+\.zip").expect("constant regex");
    let name = url
        .path_segments()
        .and_then(Iterator::last)
        .filter(|n| version(n).is_some())
        .map(str::to_owned)
        .or_else(|| {
            url.query_pairs()
                .find(|(key, _)| key == "response-content-disposition")
                .and_then(|(_, value)| names.find(&value).map(|m| m.as_str().to_owned()))
        })
        .filter(|n| version(n).is_some())
        .unwrap_or_else(|| "Linux_Unreal_Engine.zip".into());
    Ok(Blob { name, download_url: link, size: 0 })
}

fn check_status(status: reqwest::StatusCode, challenge: bool, step: &str) -> Result<()> {
    if challenge {
        bail!(
            "Epic requires a browser check during {step}. Open Epic's Linux download page in your browser, then paste its ZIP download link below. Reconnecting Fab will not resolve this check"
        );
    }
    match status.as_u16() {
        200..=299 => Ok(()),
        401 => bail!("Epic sign-in expired during {step} (HTTP 401); reconnect Epic under Adding packs → Fab"),
        404 => bail!(
            "Epic's {step} endpoint was not found (HTTP 404). This is an installer compatibility problem, not a Fab sign-in failure"
        ),
        403 if step == "Linux ZIP download" => bail!(
            "Epic rejected the ZIP download link (HTTP 403); it may have expired. Copy a fresh link from Epic's Linux download page"
        ),
        _ => bail!("Epic returned HTTP {} during {step}; check access on Epic's Linux download page", status.as_u16()),
    }
}

async fn response(req: reqwest::RequestBuilder, step: &str) -> Result<reqwest::Response> {
    let response = req.send().await.map_err(|_| anyhow::anyhow!("Epic request failed during {step}"))?;
    check_status(response.status(), response.headers().get("cf-mitigated").is_some_and(|v| v == "challenge"), step)?;
    Ok(response)
}
async fn body(req: reqwest::RequestBuilder, step: &str) -> Result<Vec<u8>> {
    let mut response = response(req, step).await?;
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| anyhow::anyhow!("Epic response interrupted"))? {
        ensure!(bytes.len() + chunk.len() <= 16 * 1024 * 1024, "Epic response too large");
        bytes.extend_from_slice(&chunk);
    }
    Ok(bytes)
}
async fn json(req: reqwest::RequestBuilder, step: &str) -> Result<Value> {
    serde_json::from_slice(&body(req, step).await?)
        .map_err(|_| anyhow::anyhow!("Epic response during {step} was not JSON"))
}

fn blobs(bytes: &[u8]) -> Vec<Blob> {
    fn walk(value: &Value, out: &mut Vec<Blob>) {
        match value {
            Value::Object(map) => {
                if let Ok(blob) = serde_json::from_value::<Blob>(value.clone())
                    && version(&blob.name).is_some()
                {
                    out.push(blob);
                }
                for child in map.values() {
                    walk(child, out);
                }
            }
            Value::Array(items) => {
                for child in items {
                    walk(child, out);
                }
            }
            _ => {}
        }
    }
    let mut out = Vec::new();
    if let Ok(value) = serde_json::from_slice::<Value>(bytes) {
        walk(&value, &mut out);
    }
    if out.is_empty() {
        // Newer Epic pages embed the same blob objects in Next's HTML rather than the retired JSON endpoint.
        let html = String::from_utf8_lossy(bytes)
            .replace("\\\"", "\"")
            .replace("\\/", "/")
            .replace("\\u0026", "&")
            .replace("&amp;", "&");
        let objects = regex::Regex::new(r"\{[^{}]*\}").expect("constant regex");
        for item in objects.find_iter(&html).filter(|item| item.len() <= 16384) {
            if let Ok(blob) = serde_json::from_str::<Blob>(item.as_str())
                && version(&blob.name).is_some()
            {
                out.push(blob);
            }
        }
    }
    out
}

async fn available(state: &crate::AppState) -> Result<Vec<Blob>> {
    let code = crate::fab::editor_website_code(state).await?;
    let jar = Arc::new(reqwest::cookie::Jar::default());
    let http = reqwest::Client::builder()
        .https_only(true)
        .cookie_provider(Arc::clone(&jar))
        .redirect(reqwest::redirect::Policy::none())
        .timeout(Duration::from_secs(60))
        .user_agent("Mozilla/5.0 Hoard Unreal installer")
        .build()?;
    let rep = response(http.get("https://www.epicgames.com/id/api/csrf"), "sign-in cookie setup").await?;
    let xsrf = rep
        .cookies()
        .find(|c| c.name() == "XSRF-TOKEN")
        .map(|c| c.value().to_owned())
        .context("Epic did not provide its sign-in cookie")?;
    response(
        http.post("https://www.epicgames.com/id/api/exchange")
            .header("x-xsrf-token", xsrf)
            .json(&serde_json::json!({"exchangeCode":code})),
        "website sign-in",
    )
    .await?;
    let redirect = json(
        http.get("https://www.epicgames.com/id/api/redirect").query(&[("redirectUrl", format!("{SITE}/en-US/linux"))]),
        "website session exchange",
    )
    .await?;
    let sid = redirect.get("sid").and_then(Value::as_str).context("Epic did not provide a website session")?;
    response(http.get(format!("{SITE}/id/api/set-sid")).query(&[("sid", sid)]), "Unreal website session setup").await?;
    json(http.get(format!("{SITE}/api/cosmos/auth")), "Unreal website authentication").await?;
    let eula = json(
        http.get(format!("{SITE}/api/cosmos/eula/accept")).query(&[("eulaId", "unreal_engine2"), ("locale", "en")]),
        "Unreal agreement check",
    )
    .await?;
    ensure!(
        eula.get("accepted").and_then(Value::as_bool) == Some(true),
        "Open https://www.unrealengine.com/en-US/linux and review Epic's Unreal Engine agreement, then retry"
    );
    let mut found = match body(http.get(format!("{SITE}/api/blobs/linux")), "Linux download listing").await {
        Ok(data) => blobs(&data),
        Err(_) => vec![],
    };
    if found.is_empty() {
        found = blobs(&body(http.get(format!("{SITE}/en-US/linux")), "Linux download page").await?);
    }
    ensure!(
        !found.is_empty(),
        "Epic did not return any Linux editor downloads; check access at https://www.unrealengine.com/en-US/linux"
    );
    Ok(found)
}

pub(super) async fn install(
    state: &crate::AppState,
    root: &Path,
    requested: &str,
    generation: u64,
    download_link: Option<String>,
) -> Result<Tool> {
    ensure!(can_download(), "Automatic Unreal installation requires Linux x86-64");
    let requested = requested.trim();
    // Also validates the cache directory's name before it reaches the filesystem.
    image_ref(requested)?;
    ensure!(
        requested == "latest" || requested.bytes().all(|b| b.is_ascii_digit() || b == b'.'),
        "Use latest or an Unreal 5 version"
    );
    std::fs::create_dir_all(root)?;
    let root = std::fs::canonicalize(root)?;
    let canceled = || !SLOT.current(generation);
    let _lock = lock(&root.join(format!("epic-{requested}.lock")), &canceled).await?;
    let dest = root.join(format!("epic-{requested}"));
    if dest.exists() {
        let complete: Value = serde_json::from_slice(
            &std::fs::read(dest.join(".complete.json"))
                .context("Incomplete Unreal installation; move it aside before retrying")?,
        )?;
        ensure!(
            complete.get("source").and_then(Value::as_str) == Some("Epic Linux download"),
            "Invalid Unreal installation marker"
        );
        return probe(&dest.join(EDITOR), &canceled).await;
    }
    ensure!(SLOT.set(generation, Status::Downloading), "Canceled");
    // Keep a completed download through extraction/loader failures. It can be retried without Epic access.
    let cached = root.join(format!(".epic-{requested}-download"));
    let receipt = if cached.exists() && download_link.is_none() {
        let receipt = cached_download(&cached)?;
        crate::room::editor_fits(receipt.size, true)?;
        receipt
    } else {
        let blob = if let Some(link) = download_link {
            browser_blob(link)?
        } else {
            choose(available(state).await?, requested)?
        };
        // Epic lists each archive's size: one that can't fit isn't downloaded at all. A browser link's isn't known
        // until the download starts, and is looked at then.
        crate::room::editor_fits(blob.size, false)?;
        download(&root, &cached, blob, generation).await?
    };
    ensure!(!canceled(), "Canceled");
    let activity = crate::activity::start("unreal", "Extracting the Linux editor", None);
    let scratch = tempfile::Builder::new().prefix(".epic-").tempdir_in(&root)?;
    let archive = cached.join("editor.zip");
    let tree = scratch.path().join("install");
    std::fs::create_dir(&tree)?;
    let out = tree.clone();
    tokio::task::spawn_blocking(move || extract_zip(&archive, &out, &|| !SLOT.current(generation))).await??;
    let tree = engine_root(&tree)?;
    let tool = probe(&tree.join(EDITOR), &canceled).await?;
    if let Some((major, minor, patch)) = version(&receipt.name) {
        ensure!(
            tool.version == format!("{major}.{minor}.{patch}"),
            "Editor version does not match Epic's archive listing"
        );
    }
    ensure!(
        requested == "latest" || format!("{}.", tool.version).starts_with(&format!("{requested}.")),
        "Downloaded editor does not match the selected Unreal version"
    );
    ensure!(!canceled(), "Canceled");
    std::fs::write(
        tree.join(".complete.json"),
        serde_json::to_vec(
            &serde_json::json!({"source":"Epic Linux download","archive":receipt.name,"version":tool.version,"sha256":receipt.sha256}),
        )?,
    )?;
    std::fs::rename(&tree, &dest)?;
    std::fs::remove_dir_all(&cached)?;
    drop(activity);
    probe(&dest.join(EDITOR), &canceled).await
}

#[derive(serde::Serialize, Deserialize)]
struct Download {
    name: String,
    size: u64,
    sha256: String,
}

fn cached_download(cached: &Path) -> Result<Download> {
    let receipt: Download = serde_json::from_slice(&std::fs::read(cached.join("download.json"))?)?;
    ensure!(
        (version(&receipt.name).is_some() || receipt.name == "Linux_Unreal_Engine.zip")
            && (1..=MAX_ZIP).contains(&receipt.size)
            && receipt.sha256.len() == 64
            && receipt.sha256.bytes().all(|b| b.is_ascii_hexdigit())
            && std::fs::metadata(cached.join("editor.zip"))?.len() == receipt.size,
        "Incomplete cached Unreal download; paste a fresh Epic ZIP link to replace it"
    );
    Ok(receipt)
}

async fn download(root: &Path, cached: &Path, blob: Blob, generation: u64) -> Result<Download> {
    let canceled = || !SLOT.current(generation);
    ensure!(!canceled(), "Canceled");
    let url = cdn(&blob.download_url)?;
    ensure!(blob.size <= MAX_ZIP, "Unreal archive is unexpectedly large");
    let activity = crate::activity::start("unreal", format!("Downloading {}", blob.name), None);
    let stage = tempfile::Builder::new().prefix(".epic-").tempdir_in(root)?;
    let archive = stage.path().join("editor.zip");
    // No session cookies or account bearer token are sent to the CDN. Signed URLs are never logged.
    let http = reqwest::Client::builder()
        .https_only(true)
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(30))
        .read_timeout(Duration::from_secs(120))
        .build()?;
    let mut response = response(http.get(url), "Linux ZIP download").await?;
    let expected = response.content_length();
    ensure!(expected.is_none_or(|n| n <= MAX_ZIP), "Unreal archive is unexpectedly large");
    if blob.size == 0
        && let Some(n) = expected
    {
        crate::room::editor_fits(n, false)?;
    }
    let mut file = tokio::fs::File::create(&archive).await?;
    let mut sha = sha2::Sha256::new();
    let mut size = 0u64;
    while let Some(chunk) =
        response.chunk().await.map_err(|_| anyhow::anyhow!("Unreal download interrupted; retry Automatic"))?
    {
        ensure!(!canceled(), "Canceled");
        crate::room::check()?;
        size += chunk.len() as u64;
        ensure!(size <= MAX_ZIP, "Unreal archive is unexpectedly large");
        sha.update(&chunk);
        file.write_all(&chunk).await?;
        if let Some(total) = expected.filter(|n| *n > 0) {
            activity.progress(size as f32 / total as f32);
        }
    }
    file.flush().await?;
    drop(file);
    ensure!(expected.is_none_or(|n| n == size) && (blob.size == 0 || blob.size == size), "Incomplete Unreal archive");
    let receipt = Download { name: blob.name, size, sha256: tools::hex(&sha.finalize()) };
    std::fs::write(stage.path().join("download.json"), serde_json::to_vec(&receipt)?)?;
    ensure!(!canceled(), "Canceled");
    if cached.exists() {
        std::fs::remove_dir_all(cached)?;
    }
    std::fs::rename(stage.path(), cached)?;
    Ok(receipt)
}

fn engine_root(tree: &Path) -> Result<PathBuf> {
    if tree.join(EDITOR).is_file() {
        return Ok(tree.to_owned());
    }
    let mut roots = Vec::new();
    for entry in std::fs::read_dir(tree)? {
        let entry = entry?;
        if entry.file_type()?.is_dir() && entry.path().join(EDITOR).is_file() {
            roots.push(entry.path());
        }
    }
    ensure!(roots.len() == 1, "Epic archive must contain one Linux Unreal Editor installation");
    Ok(roots.remove(0))
}

fn extract_zip(archive: &Path, out: &Path, canceled: &dyn Fn() -> bool) -> Result<()> {
    let mut zip = zip::ZipArchive::new(File::open(archive)?)?;
    ensure!(zip.len() <= 2_000_000, "Too many files in Unreal archive");
    let mut total = 0u64;
    let mut written = 0u64;
    let mut links = Vec::new();
    let mut buffer = vec![0u8; 128 * 1024];
    for i in 0..zip.len() {
        ensure!(!canceled(), "Canceled");
        // Unpacking stops at the cache's limit; the archive stays to try again once there's room.
        crate::room::check()?;
        let mut item = zip.by_index(i)?;
        let rel = item.enclosed_name().context("Unsafe path in Unreal archive")?;
        let name = item.name()?;
        ensure!(!name.contains('\\') && !name.contains(':'), "Unsafe path in Unreal archive");
        let dest = out.join(&rel);
        total = total.checked_add(item.size()).context("Archive size overflow")?;
        ensure!(total <= 250 * 1024 * 1024 * 1024, "Unreal archive expands beyond 250 GiB");
        if item.is_dir() {
            std::fs::create_dir_all(&dest)?;
            continue;
        }
        if let Some(parent) = dest.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let mode = item.unix_mode().unwrap_or(0o644);
        if mode & 0o170_000 == 0o120_000 {
            ensure!(item.size() <= 4096, "Invalid archive symlink");
            let mut target = String::new();
            item.read_to_string(&mut target)?;
            let path = Path::new(&target);
            ensure!(!path.is_absolute() && !target.contains('\\') && !target.contains(':'), "Unsafe archive symlink");
            let mut depth = rel.parent().map_or(0, |p| p.components().count());
            for part in path.components() {
                match part {
                    std::path::Component::Normal(_) => depth += 1,
                    std::path::Component::ParentDir => {
                        ensure!(depth > 0, "Archive symlink escapes installation");
                        depth -= 1;
                    }
                    std::path::Component::CurDir => {}
                    _ => bail!("Unsafe archive symlink"),
                }
            }
            links.push((dest, target));
            continue;
        }
        let mut file = OpenOptions::new().write(true).create_new(true).open(&dest)?;
        loop {
            ensure!(!canceled(), "Canceled");
            let n = item.read(&mut buffer)?;
            if n == 0 {
                break;
            }
            written += n as u64;
            ensure!(written <= 250 * 1024 * 1024 * 1024, "Unreal archive expands beyond 250 GiB");
            std::io::Write::write_all(&mut file, &buffer[..n])?;
        }
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&dest, std::fs::Permissions::from_mode(mode & 0o777))?;
        }
    }
    // Links are installed last, so no file extraction can follow one outside the fresh directory.
    #[cfg(not(unix))]
    ensure!(links.is_empty(), "Linux engine symlinks require Linux");
    #[cfg(unix)]
    for (dest, target) in &links {
        ensure!(!canceled(), "Canceled");
        std::os::unix::fs::symlink(target, dest)?;
    }
    #[cfg(unix)]
    for (dest, _) in &links {
        ensure!(
            std::fs::canonicalize(dest)?.starts_with(std::fs::canonicalize(out)?),
            "Archive symlink escapes installation"
        );
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn completed_download_can_be_reused_but_partial_files_are_rejected() {
        let temp = tempfile::tempdir().unwrap();
        let receipt = Download { name: "Linux_Unreal_Engine_5.8.4.zip".into(), size: 4, sha256: "a".repeat(64) };
        std::fs::write(temp.path().join("download.json"), serde_json::to_vec(&receipt).unwrap()).unwrap();
        std::fs::write(temp.path().join("editor.zip"), b"test").unwrap();
        assert_eq!(cached_download(temp.path()).unwrap().name, receipt.name);
        std::fs::write(temp.path().join("editor.zip"), b"cut").unwrap();
        assert!(cached_download(temp.path()).is_err());
    }

    #[test]
    fn browser_link_uses_the_archive_name_without_recording_its_signature() {
        let blob = browser_blob("https://ucs-blob-store.s3-accelerate.amazonaws.com/blobs/opaque?X-Amz-Signature=secret&response-content-disposition=inline%3Bfilename%2A%3DUTF-8%27%27Linux_Unreal_Engine_5.8.4.zip".into()).unwrap();
        assert_eq!(blob.name, "Linux_Unreal_Engine_5.8.4.zip");
        assert!(browser_blob("https://example.com/Linux_Unreal_Engine_5.8.4.zip".into()).is_err());
        assert!(
            browser_blob("https://ucs-blob-store.s3-accelerate.amazonaws.com.evil.example/blobs/x".into()).is_err()
        );
    }
    #[test]
    fn endpoint_and_browser_failures_do_not_blame_the_saved_sign_in() {
        let missing = check_status(reqwest::StatusCode::NOT_FOUND, false, "cookie setup").unwrap_err().to_string();
        assert!(missing.contains("cookie setup") && missing.contains("HTTP 404"));
        assert!(!missing.contains("reconnect"));
        let challenge = check_status(reqwest::StatusCode::FORBIDDEN, true, "website session").unwrap_err().to_string();
        assert!(challenge.contains("browser check") && challenge.contains("website session"));
        assert!(
            check_status(reqwest::StatusCode::UNAUTHORIZED, false, "sign-in")
                .unwrap_err()
                .to_string()
                .contains("reconnect")
        );
        assert!(check_status(reqwest::StatusCode::OK, false, "download").is_ok());
    }
    #[test]
    fn finds_real_versions_in_json_and_embedded_html() {
        let data=br#"{"blobs":[{"name":"Linux_Unreal_Engine_5.9.1.zip","downloadUrl":"https://ucs-blob-store.s3-accelerate.amazonaws.com/blobs/test","size":100},{"name":"Linux_Fab_5.9.0.zip","downloadUrl":"https://example.com/plugin"},{"name":"Linux_Unreal_Engine_5.10.0.zip","downloadUrl":"https://ucs-blob-store.s3-accelerate.amazonaws.com/blobs/test"}]}"#;
        assert_eq!(choose(blobs(data), "latest").unwrap().name, "Linux_Unreal_Engine_5.10.0.zip");
        assert_eq!(choose(blobs(data), "5.9").unwrap().name, "Linux_Unreal_Engine_5.9.1.zip");
        assert!(choose(blobs(data), "5.8").is_err());
        let listing = br#"{"blobs":[{"name":"Linux_Unreal_Engine_5.7.3.zip","createdAt":"2026-01-15T10:00:00Z","size":12345678,"url":"https://ucs-blob-store.s3-accelerate.amazonaws.com/blob"}]}"#;
        assert_eq!(choose(blobs(listing), "5.7").unwrap().size, 12_345_678);
        let html = format!(
            "<script>self.__next_f.push([1,{}])</script>",
            serde_json::to_string(&String::from_utf8_lossy(data)).unwrap()
        );
        assert_eq!(blobs(html.as_bytes()).len(), 2);
        assert!(cdn("https://evil.example/Unreal.zip").is_err());
        assert!(cdn("https://epicgames.com.evil.example/a").is_err());
        assert!(cdn("http://ucs-blob-store.s3-accelerate.amazonaws.com/a").is_err());
    }

    fn archive(dir: &Path, name: &str, content: &[u8]) -> PathBuf {
        let path = dir.join("test.zip");
        let mut zip = zip::ZipWriter::new(File::create(&path).unwrap());
        zip.start_file(name, zip::write::SimpleFileOptions::default().unix_permissions(0o755)).unwrap();
        std::io::Write::write_all(&mut zip, content).unwrap();
        zip.finish().unwrap();
        path
    }

    #[test]
    fn extracts_executables_and_refuses_traversal_or_cancellation() {
        let temp = tempfile::tempdir().unwrap();
        let out = temp.path().join("out");
        std::fs::create_dir(&out).unwrap();
        let path = archive(temp.path(), EDITOR, b"test executable");
        extract_zip(&path, &out, &|| false).unwrap();
        assert_eq!(engine_root(&out).unwrap(), out);
        assert_eq!(std::fs::read(out.join(EDITOR)).unwrap(), b"test executable");
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            assert_eq!(std::fs::metadata(out.join(EDITOR)).unwrap().permissions().mode() & 0o777, 0o755);
        }
        let path = archive(temp.path(), "../escaped", b"bad");
        assert!(extract_zip(&path, &out, &|| false).is_err());
        assert!(!temp.path().join("escaped").exists());
        let path = archive(temp.path(), "must-not-write", b"no");
        assert!(extract_zip(&path, &out, &|| true).is_err());
        assert!(!out.join("must-not-write").exists());
    }
}
