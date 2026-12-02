//! Independent implementations of documented store protocols; no third-party downloader code is bundled.
use super::{Options, Store, http};
use anyhow::{Context, Result, bail, ensure};
use serde_json::{Value, json};
use std::{
    collections::{BTreeMap, HashSet},
    path::{Path, PathBuf},
};

#[derive(Clone)]
pub(super) struct Item {
    pub id: String,
    pub title: String,
    pub url: String,
    pub description: String,
    pub revision: String,
    data: Value,
}
fn text(v: &Value, key: &str) -> String {
    v[key].as_str().unwrap_or_default().to_owned()
}
fn hash(v: &Value) -> String {
    blake3::hash(v.to_string().as_bytes()).to_hex().to_string()
}
fn array<'a>(v: &'a Value, key: &str) -> Result<&'a Vec<Value>> {
    v[key].as_array().context("invalid store listing")
}
fn identifier(s: &str) -> Result<&str> {
    ensure!(
        !s.is_empty() && s.len() < 200 && s.chars().all(|c| c.is_ascii_alphanumeric() || "_-".contains(c)),
        "invalid store item identifier"
    );
    Ok(s)
}
pub(super) async fn validate(store: Store, token: &str) -> Result<()> {
    match store {
        Store::Itch => {
            let v = http::json(store, "https://api.itch.io/profile", token).await?;
            ensure!(v["user"]["id"].is_number(), "invalid profile");
        }
        Store::Blenderkit => {
            let v = http::json(store, "https://www.blendkit.com/api/v1/me/", token).await?;
            ensure!(v["user"].is_object() || v["id"].is_number(), "invalid profile");
        }
        _ => {}
    }
    Ok(())
}
pub(super) async fn library(store: Store, token: &str, options: &Options) -> Result<Vec<Item>> {
    match store {
        Store::Itch => itch_library(token).await,
        Store::Polyhaven => {
            let v = http::json(store, "https://api.polyhaven.com/assets", "").await?;
            let mut items = Vec::new();
            for (id, data) in v.as_object().context("invalid catalog")? {
                let enabled = match data["type"].as_u64() {
                    Some(0) => options.hdris,
                    Some(1) => options.materials,
                    Some(2) => options.models,
                    _ => false,
                };
                if !enabled {
                    continue;
                }
                identifier(id)?;
                items.push(Item {
                    id: id.clone(),
                    title: text(data, "name"),
                    url: format!("https://polyhaven.com/a/{id}"),
                    description: format!("{}\nSource: Poly Haven. License: CC0.", text(data, "description")),
                    revision: if data["files_hash"].is_string() {
                        text(data, "files_hash")
                    } else {
                        hash(&json!([data["date_published"], data["max_resolution"]]))
                    },
                    data: data.clone(),
                });
            }
            Ok(items)
        }
        Store::Ambientcg => ambient_library(options).await,
        Store::Blenderkit => blender_library(token, options).await,
        Store::Unity => {
            let folder = PathBuf::from(&options.folder);
            crate::heavy::run("unity-catalog", move || unity_library(&folder)).await?
        }
    }
}
async fn itch_library(token: &str) -> Result<Vec<Item>> {
    let mut items = BTreeMap::new();
    for page in 1..=10000 {
        let v =
            http::json(Store::Itch, &format!("https://api.itch.io/profile/owned-keys?page={page}&per_page=100"), token)
                .await?;
        let keys = array(&v, "owned_keys")?;
        if keys.is_empty() {
            return Ok(items.into_values().collect());
        }
        for key in keys {
            let game = &key["game"];
            if game["classification"].as_str() != Some("assets") {
                continue;
            }
            let id = game["id"].as_u64().context("missing game ID")?.to_string();
            items.entry(id.clone()).or_insert_with(|| Item {
                id,
                title: text(game, "title"),
                url: text(game, "url"),
                description: text(game, "short_text"),
                revision: String::new(),
                data: key.clone(),
            });
        }
        // A short page is not the end: hidden/deleted projects leave holes in owned-keys pages.
    }
    bail!("owned library exceeds page limit")
}
/// Upload revisions change independently of a project's metadata.
pub(super) async fn resolve(store: Store, token: &str, item: &Item) -> Result<Item> {
    let mut item = item.clone();
    if store == Store::Itch {
        let key = item.data["id"].as_u64().context("missing download key")?;
        let v = http::json(
            store,
            &format!("https://api.itch.io/games/{}/uploads?download_key_id={key}", identifier(&item.id)?),
            token,
        )
        .await?;
        let uploads: Vec<Value> = array(&v, "uploads")?
            .iter()
            .filter(|u| {
                let name = text(u, "filename");
                !u["demo"].as_bool().unwrap_or(false)
                    && !u["preorder"].as_bool().unwrap_or(false)
                    && u["storage"].as_str() != Some("external")
                    && downloadable(&name)
            })
            .cloned()
            .collect();
        item.revision = hash(&Value::Array(uploads.clone()));
        item.data = json!({"key":key,"uploads":uploads});
    }
    Ok(item)
}
fn downloadable(name: &str) -> bool {
    super::candidate(name)
        || matches!(crate::ingest::ext_of(name).as_str(), "zip" | "7z" | "rar" | "tar" | "gz" | "tgz" | "unitypackage")
}
async fn ambient_library(options: &Options) -> Result<Vec<Item>> {
    let mut items = BTreeMap::new();
    for offset in (0..100_000).step_by(100) {
        let v = http::json(
            Store::Ambientcg,
            &format!(
                "https://ambientcg.com/api/v2/full_json?limit=100&offset={offset}&include=downloadData&sort=Alphabet"
            ),
            "",
        )
        .await?;
        let assets = array(&v, "foundAssets")?;
        if assets.is_empty() {
            return Ok(items.into_values().collect());
        }
        for data in assets {
            let enabled = match data["dataType"].as_str() {
                Some("3DModel") => options.models,
                Some("HDRI") => options.hdris,
                Some("Material" | "Atlas" | "Decal" | "PlainTexture" | "Terrain" | "Brush") => options.materials,
                _ => false,
            };
            if !enabled {
                continue;
            }
            let id = text(data, "assetId");
            identifier(&id)?;
            let revision = hash(&json!([data["releaseDate"], data["downloadFolders"]]));
            items.insert(
                id.clone(),
                Item {
                    id: id.clone(),
                    title: text(data, "displayName"),
                    url: format!("https://ambientcg.com/a/{id}"),
                    description: format!("{}\nSource: ambientCG. License: CC0.", text(data, "description")),
                    revision,
                    data: data.clone(),
                },
            );
        }
        if v["nextPageHttp"].as_str().is_none_or(str::is_empty) {
            return Ok(items.into_values().collect());
        }
    }
    bail!("catalog exceeds page limit")
}
async fn blender_library(token: &str, options: &Options) -> Result<Vec<Item>> {
    let mut next = "https://www.blendkit.com/api/v1/search/?query=bookmarks_rating:1&page_size=100".to_owned();
    let mut seen = HashSet::new();
    let mut items = BTreeMap::new();
    for _ in 0..10000 {
        ensure!(seen.insert(next.clone()), "repeated catalog page");
        let v = http::json(Store::Blenderkit, &next, token).await?;
        for data in array(&v, "results")? {
            // Models can use GLB or Blender; HDR files are portable. Procedural material/scene/node assets are not.
            let enabled = match data["assetType"].as_str() {
                Some("model" | "printable") => options.models,
                Some("hdr") => options.hdris,
                _ => false,
            };
            if !enabled {
                continue;
            }
            let id = text(data, "assetBaseId");
            identifier(&id)?;
            items.insert(
                id.clone(),
                Item {
                    id: id.clone(),
                    title: text(data, "displayName"),
                    url: format!("https://www.blendkit.com/asset-gallery-detail/{id}/"),
                    description: format!("{}\nLicense: {}", text(data, "description"), text(data, "license")),
                    revision: hash(&json!([data["id"], data["files"]])),
                    data: data.clone(),
                },
            );
        }
        match v["next"].as_str().filter(|s| !s.is_empty()) {
            Some(url) => url.clone_into(&mut next),
            None => return Ok(items.into_values().collect()),
        }
    }
    bail!("bookmark library exceeds page limit")
}

#[derive(Debug)]
struct File {
    path: String,
    url: String,
    size: Option<u64>,
    md5: Option<String>,
}
fn file(v: &Value, path: &str) -> Result<File> {
    Ok(File {
        path: crate::fab::safe_path(path)?,
        url: v["url"].as_str().context("missing download address")?.to_owned(),
        size: v["size"].as_u64(),
        md5: v["md5"].as_str().map(str::to_owned),
    })
}
fn filename(url: &str) -> Result<String> {
    let parsed = reqwest::Url::parse(url).context("invalid file address")?;
    let name = parsed.path_segments().and_then(Iterator::last).context("missing filename")?;
    crate::fab::safe_path(name)
}
fn resolution(v: &Value, limit: u32) -> Option<&Value> {
    v.as_object()?
        .iter()
        .filter_map(|(k, v)| Some((k.trim_end_matches(['k', 'K']).parse::<u32>().ok()?, v)))
        .filter(|(k, _)| *k <= limit)
        .max_by_key(|(k, _)| *k)
        .map(|(_, v)| v)
}
fn poly_files(v: &Value, kind: u64, limit: u32) -> Result<Vec<File>> {
    let mut files = Vec::new();
    if kind == 2 {
        let formats = resolution(&v["gltf"], limit).context("no model at requested resolution")?;
        let model = &formats["gltf"];
        files.push(file(model, &filename(model["url"].as_str().context("missing model URL")?)?)?);
        for (path, dep) in model["include"].as_object().context("missing model dependencies")? {
            files.push(file(dep, path)?);
        }
    } else {
        for (map, resolutions) in v.as_object().context("invalid files response")? {
            if kind == 0 && map != "hdri" {
                continue;
            }
            if kind == 1 && matches!(map.as_str(), "blend" | "gltf" | "usd" | "fbx" | "nor_dx") {
                continue;
            }
            let Some(formats) = resolution(resolutions, limit) else { continue };
            let prefs: &[&str] = if kind == 0 { &["exr", "hdr"] } else { &["png", "exr", "jpg"] };
            if let Some(value) = prefs.iter().find_map(|p| formats.get(p)) {
                files.push(file(value, &filename(value["url"].as_str().context("missing map URL")?)?)?);
            }
        }
    }
    ensure!(!files.is_empty(), "no supported files at requested resolution");
    Ok(files)
}
fn ambient_files(v: &Value, limit: u32) -> Result<Vec<File>> {
    let mut downloads = Vec::new();
    if let Some(folders) = v["downloadFolders"].as_object() {
        for folder in folders.values() {
            if let Some(categories) = folder["downloadFiletypeCategories"].as_object() {
                for category in categories.values() {
                    if let Some(files) = category["downloads"].as_array() {
                        downloads.extend(files.iter());
                    }
                }
            }
        }
    }
    // Pick one resolution/encoding for the asset, rather than every duplicate representation.
    let best = downloads
        .into_iter()
        .filter_map(|v| {
            let name = text(v, "fileName");
            if !downloadable(&name) {
                return None;
            }
            let attr = text(v, "attribute").to_ascii_uppercase();
            let k = attr.split('K').next().and_then(|s| s.parse::<u32>().ok());
            if k.is_some_and(|n| n > limit) {
                return None;
            }
            let format = if attr.contains("PNG") {
                3
            } else if attr.contains("EXR") {
                2
            } else {
                1
            };
            Some(((k.unwrap_or(0), format), v))
        })
        .max_by_key(|(rank, _)| *rank)
        .map(|(_, v)| v)
        .context("no supported catalog download")?;
    Ok(vec![File {
        path: crate::fab::safe_path(&text(best, "fileName"))?,
        url: text(best, "downloadLink"),
        size: best["size"].as_u64(),
        md5: None,
    }])
}
fn blender_file(data: &Value, limit: u32) -> Result<&Value> {
    let files = array(data, "files")?;
    if matches!(data["assetType"].as_str(), Some("model" | "printable")) {
        if let Some(v) = files.iter().find(|f| f["fileType"] == "gltf") {
            return Ok(v);
        }
        for k in [8, 4, 2, 1] {
            if k <= limit
                && let Some(v) = files.iter().find(|f| f["fileType"] == format!("resolution_{k}K"))
            {
                return Ok(v);
            }
        }
        return files.iter().find(|f| f["fileType"] == "blend").context("missing model file");
    }
    for k in [8, 4, 2, 1] {
        if k <= limit
            && let Some(v) = files.iter().find(|f| f["fileType"] == format!("resolution_{k}K"))
        {
            return Ok(v);
        }
    }
    files
        .iter()
        .find(|f| {
            matches!(f["fileType"].as_str(), Some("hdr" | "blend"))
                && matches!(crate::ingest::ext_of(&text(f, "filename")).as_str(), "hdr" | "exr")
        })
        .context("missing HDR file")
}

pub(super) async fn download(
    store: Store,
    token: &str,
    options: &Options,
    item: &Item,
    dir: &Path,
    max: u64,
) -> Result<()> {
    if store == Store::Unity {
        let path = PathBuf::from(item.data["path"].as_str().context("missing cache file")?);
        let before = tokio::fs::metadata(&path).await?;
        ensure!(before.len() <= max, "package exceeds size limit");
        let dest = dir.join("package.unitypackage");
        super::wizard::update(|p| {
            p.phase = "download".into();
            p.file = Some("package.unitypackage".into());
            p.files_done = 0;
            p.files_total = 1;
        });
        super::wizard::flush();
        let copied = tokio::fs::copy(&path, &dest).await?;
        super::wizard::update(|p| p.bytes += copied);
        super::wizard::phase("checksum");
        let after = tokio::fs::metadata(&path).await?;
        ensure!(
            before.len() == after.len() && before.modified()? == after.modified()?,
            "Unity download is still changing"
        );
        let copy = dest.clone();
        let digest = crate::heavy::run("unity-hash", move || digest_file(&copy)).await??;
        ensure!(digest == item.revision, "Unity download changed during import");
        super::wizard::update(|p| p.files_done = 1);
        super::wizard::flush();
        return Ok(());
    }
    let files = match store {
        Store::Polyhaven => poly_files(
            &http::json(store, &format!("https://api.polyhaven.com/files/{}", identifier(&item.id)?), "").await?,
            item.data["type"].as_u64().unwrap_or(99),
            options.resolution,
        )?,
        Store::Ambientcg => ambient_files(&item.data, options.resolution)?,
        Store::Itch => {
            let key = item.data["key"].as_u64().context("missing download key")?;
            let mut files = Vec::new();
            for upload in array(&item.data, "uploads")? {
                let id = upload["id"].as_u64().context("missing upload ID")?;
                let name = crate::fab::safe_path(&text(upload, "filename"))?;
                files.push(File {
                    path: format!("{id}/{name}"),
                    url: format!("https://api.itch.io/uploads/{id}/download?download_key_id={key}"),
                    size: None,
                    md5: None,
                });
            }
            files
        }
        Store::Blenderkit => {
            let f = blender_file(&item.data, options.resolution)?;
            let raw = f["downloadUrl"].as_str().context("missing download endpoint")?;
            let mut endpoint = http::url(store, raw, true)?;
            endpoint.query_pairs_mut().append_pair("scene_uuid", &uuid::Uuid::new_v4().to_string());
            let value = http::json(store, endpoint.as_str(), token).await?;
            let url = value["filePath"]
                .as_str()
                .or_else(|| value["filePaths"].as_array()?.first()?["url"].as_str())
                .context("missing signed download")?
                .to_owned();
            let path = text(f, "filename").rsplit('/').next().unwrap_or_default().to_owned();
            vec![File { path: crate::fab::safe_path(&path)?, url, size: f["fileUploadSize"].as_u64(), md5: None }]
        }
        Store::Unity => unreachable!(),
    };
    let mut left = max;
    let mut names = HashSet::new();
    let total = files.len();
    for (index, f) in files.into_iter().enumerate() {
        super::wizard::update(|p| {
            p.phase = "download".into();
            p.file = Some(f.path.clone());
            p.files_done = index;
            p.files_total = total;
        });
        ensure!(names.insert(f.path.to_ascii_lowercase()), "duplicate download path");
        let path = dir.join(&f.path);
        if let Some(parent) = path.parent() {
            tokio::fs::create_dir_all(parent).await?;
        }
        http::download(store, &f.url, token, &path, &mut left, f.size).await?;
        if let Some(expected) = f.md5 {
            super::wizard::phase("checksum");
            let digest = crate::heavy::run("store-checksum", move || {
                use md5::{Digest as _, Md5};
                use std::io::Read as _;
                let mut input = std::fs::File::open(path)?;
                let mut hash = Md5::new();
                let mut buf = vec![0u8; 65536];
                loop {
                    let n = input.read(&mut buf)?;
                    if n == 0 {
                        break;
                    }
                    hash.update(&buf[..n]);
                }
                Ok::<_, anyhow::Error>(format!("{:x}", hash.finalize()))
            })
            .await??;
            ensure!(digest.eq_ignore_ascii_case(&expected), "store checksum mismatch");
        }
        super::wizard::update(|p| p.files_done = index + 1);
        super::wizard::flush();
    }
    Ok(())
}

pub(super) fn unity_default() -> String {
    if cfg!(windows) {
        std::env::var_os("APPDATA").map(PathBuf::from).map(|p| p.join("Unity/Asset Store-5.x"))
    } else {
        std::env::var_os("HOME").map(PathBuf::from).map(|p| {
            p.join(if cfg!(target_os = "macos") {
                "Library/Unity/Asset Store-5.x"
            } else {
                ".local/share/unity3d/Asset Store-5.x"
            })
        })
    }
    .map_or_default(|p| p.to_string_lossy().into_owned())
}
fn digest_file(path: &Path) -> Result<String> {
    let mut hash = blake3::Hasher::new();
    hash.update_reader(std::fs::File::open(path)?)?;
    Ok(hash.finalize().to_hex().to_string())
}

struct UnityHash {
    len: u64,
    modified: std::time::SystemTime,
    digest: String,
}
static UNITY_HASHES: std::sync::LazyLock<std::sync::Mutex<BTreeMap<PathBuf, UnityHash>>> =
    std::sync::LazyLock::new(|| std::sync::Mutex::new(BTreeMap::new()));
fn unity_digest(path: &Path, meta: &std::fs::Metadata) -> Result<String> {
    let modified = meta.modified()?;
    {
        let cache = UNITY_HASHES.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
        if let Some(old) = cache.get(path).filter(|old| old.len == meta.len() && old.modified == modified) {
            return Ok(old.digest.clone());
        }
    }
    let digest = digest_file(path)?;
    let after = std::fs::metadata(path)?;
    ensure!(after.len() == meta.len() && after.modified()? == modified, "Unity cache file is changing");
    let mut cache = UNITY_HASHES.lock().unwrap_or_else(std::sync::PoisonError::into_inner);
    if cache.len() >= 100_000 {
        cache.clear();
    }
    cache.insert(path.to_owned(), UnityHash { len: meta.len(), modified, digest: digest.clone() });
    Ok(digest)
}

fn unity_library(root: &Path) -> Result<Vec<Item>> {
    fn walk(root: &Path, dir: &Path, depth: usize, out: &mut Vec<Item>) -> Result<()> {
        ensure!(depth <= 32 && out.len() < 100_000, "Unity cache exceeds scan limit");
        for entry in std::fs::read_dir(dir)? {
            let entry = entry?;
            let kind = entry.file_type()?;
            let path = entry.path();
            if kind.is_symlink() {
                continue;
            }
            if kind.is_dir() {
                walk(root, &path, depth + 1, out)?;
            } else if kind.is_file() && path.extension().is_some_and(|x| x.eq_ignore_ascii_case("unitypackage")) {
                let meta = entry.metadata()?;
                if meta.modified()?.elapsed().is_ok_and(|age| age.as_secs() < 60) {
                    continue;
                }
                let rel = path.strip_prefix(root)?.to_string_lossy();
                out.push(Item {
                    id: blake3::hash(rel.as_bytes()).to_hex().to_string(),
                    title: path.file_stem().unwrap_or_default().to_string_lossy().into_owned(),
                    url: "https://assetstore.unity.com/account/assets".into(),
                    description: "Imported from the Unity Asset Store download cache.".into(),
                    revision: unity_digest(&path, &meta)?,
                    data: json!({"path":path}),
                });
            }
        }
        Ok(())
    }
    let mut out = Vec::new();
    walk(root, root, 0, &mut out)?;
    Ok(out)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn poly_model_keeps_relative_dependencies_and_respects_resolution() {
        let v = json!({"gltf":{"2k":{"gltf":{"url":"https://dl.polyhaven.org/model.gltf","size":5,"include":{"textures/a.png":{"url":"https://dl.polyhaven.org/a.png","size":4},"model.bin":{"url":"https://dl.polyhaven.org/model.bin","size":3}}}},"8k":{"gltf":{"url":"https://dl.polyhaven.org/large.gltf"}}}});
        let files = poly_files(&v, 2, 2).unwrap();
        assert_eq!(files.len(), 3);
        assert!(files.iter().any(|f| f.path == "textures/a.png"));
        assert!(poly_files(&v, 2, 1).is_err());
        let mut bad = v.clone();
        bad["gltf"]["2k"]["gltf"]["include"]["../escape.png"] = json!({"url":"https://dl.polyhaven.org/a.png"});
        assert!(poly_files(&bad, 2, 2).is_err());
    }
    #[test]
    fn ambient_selects_one_encoding_and_never_exceeds_requested_resolution() {
        let v = json!({"downloadFolders":{"default":{"downloadFiletypeCategories":{"zip":{"downloads":[
            {"fileName":"Stone_2K-JPG.zip","attribute":"2K-JPG","downloadLink":"https://ambientcg.com/a"},
            {"fileName":"Stone_2K-PNG.zip","attribute":"2K-PNG","downloadLink":"https://ambientcg.com/b"},
            {"fileName":"Stone_8K-PNG.zip","attribute":"8K-PNG","downloadLink":"https://ambientcg.com/c"}]}}}}});
        assert_eq!(ambient_files(&v, 2).unwrap()[0].path, "Stone_2K-PNG.zip");
        assert!(ambient_files(&v, 1).is_err());
    }
    #[test]
    fn blender_prefers_portable_glb_over_blend_and_ignores_thumbnails() {
        let v =
            json!({"assetType":"model","files":[{"fileType":"thumbnail"},{"fileType":"blend"},{"fileType":"gltf"}]});
        assert_eq!(blender_file(&v, 2).unwrap()["fileType"], "gltf");
    }
    #[tokio::test]
    #[ignore = "downloads a small public model and material from the live catalogs"]
    async fn live_public_catalog_downloads() {
        let options = Options { resolution: 1, ..Options::default() };
        let poly = Item {
            id: "dirty_football".into(),
            title: "Dirty football".into(),
            url: String::new(),
            description: String::new(),
            revision: String::new(),
            data: json!({"type":2}),
        };
        let dir = tempfile::tempdir().unwrap();
        download(Store::Polyhaven, "", &options, &poly, dir.path(), 32 << 20).await.unwrap();
        assert!(dir.path().join("dirty_football_1k.gltf").is_file());
        assert!(dir.path().join("dirty_football.bin").is_file());
        assert!(dir.path().join("textures/dirty_football_diff_1k.jpg").is_file());
        assert!(crate::ingest::prepare_store(dir.path(), 32 << 20, "live-poly").unwrap() > 0);
        let v = http::json(
            Store::Ambientcg,
            "https://ambientcg.com/api/v2/full_json?id=WoodFloor051&include=downloadData",
            "",
        )
        .await
        .unwrap();
        let data = array(&v, "foundAssets").unwrap()[0].clone();
        let ambient = Item {
            id: "WoodFloor051".into(),
            title: "Wood floor".into(),
            url: String::new(),
            description: String::new(),
            revision: String::new(),
            data,
        };
        let dir = tempfile::tempdir().unwrap();
        download(Store::Ambientcg, "", &options, &ambient, dir.path(), 64 << 20).await.unwrap();
        assert!(crate::ingest::prepare_store(dir.path(), 128 << 20, "live-ambient").unwrap() > 0);
    }
    #[test]
    fn blender_original_hdr_and_changed_unity_files_are_not_missed() {
        let v = json!({"assetType":"hdr","files":[{"fileType":"blend","filename":"original.hdr"}]});
        assert_eq!(blender_file(&v, 2).unwrap()["filename"], "original.hdr");
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("package.unitypackage");
        std::fs::write(&path, "one").unwrap();
        let first = unity_digest(&path, &std::fs::metadata(&path).unwrap()).unwrap();
        assert_eq!(first, unity_digest(&path, &std::fs::metadata(&path).unwrap()).unwrap());
        std::fs::write(&path, "changed contents").unwrap();
        assert_ne!(first, unity_digest(&path, &std::fs::metadata(&path).unwrap()).unwrap());
    }
    #[tokio::test]
    #[ignore = "downloads a small free HDRI from the live BlenderKit service"]
    async fn live_blenderkit_download() {
        let data = http::json(
            Store::Blenderkit,
            "https://www.blendkit.com/api/v1/search/?query=asset_type:hdr+is_free:true&page_size=1",
            "",
        )
        .await
        .unwrap()["results"][0]
            .clone();
        let item = Item {
            id: text(&data, "assetBaseId"),
            title: text(&data, "displayName"),
            url: String::new(),
            description: String::new(),
            revision: String::new(),
            data,
        };
        let dir = tempfile::tempdir().unwrap();
        download(Store::Blenderkit, "", &Options { resolution: 1, ..Options::default() }, &item, dir.path(), 32 << 20)
            .await
            .unwrap();
        assert!(crate::ingest::prepare_store(dir.path(), 32 << 20, "live-blender").unwrap() > 0);
    }
}
