//! Bounded manifest/chunk downloads and portable-file filtering. No archive, executable or Unreal project is run.
use super::client::Build;
use crate::stores::wizard;
use anyhow::{Context, Result, bail, ensure};
use egs_api::api::types::download_manifest::DownloadManifest;
use sha1::{Digest as _, Sha1};
use std::collections::HashSet;
use std::io::Read as _;
use std::path::Path;
use std::time::Duration;
use tokio::io::AsyncWriteExt as _;
use tokio_util::sync::CancellationToken;

const MANIFEST_LIMIT: usize = 64 * 1024 * 1024;
const CHUNK_LIMIT: usize = 32 * 1024 * 1024;

fn cdn_url(s: &str) -> Result<reqwest::Url> {
    let url = reqwest::Url::parse(s).map_err(|_| anyhow::anyhow!("invalid Fab CDN address"))?;
    let host = url.host_str().context("missing CDN host")?;
    ensure!(
        url.scheme() == "https"
            && url.username().is_empty()
            && url.password().is_none()
            && url.port().is_none()
            && ["epicgames.com", "unrealengine.com", "cloudfront.net", "akamaized.net", "akamaistream.net"]
                .iter()
                .any(|suffix| host == *suffix || host.ends_with(&format!(".{suffix}"))),
        "unexpected Fab CDN address"
    );
    Ok(url)
}

async fn bytes(url: &str, limit: usize, cancel: &CancellationToken) -> Result<Vec<u8>> {
    let url = cdn_url(url)?;
    let download = async {
        let mut response = crate::context::web()
            .get(url)
            .timeout(Duration::from_secs(90))
            .send()
            .await
            .map_err(|_| anyhow::anyhow!("Fab download failed"))?;
        ensure!(response.status().is_success(), "Fab download refused ({})", response.status().as_u16());
        ensure!(response.content_length().is_none_or(|n| n <= limit as u64), "Fab download too large");
        let mut result = Vec::new();
        while let Some(chunk) = response.chunk().await.map_err(|_| anyhow::anyhow!("Fab download interrupted"))? {
            ensure!(result.len() + chunk.len() <= limit, "Fab download too large");
            result.extend_from_slice(&chunk);
            wizard::bytes(chunk.len());
        }
        Ok(result)
    };
    tokio::select! { () = cancel.cancelled() => bail!("canceled"), result = download => result } // spelling: allow (Tokio API)
}

fn u32_at(bytes: &[u8], offset: usize) -> Result<u32> {
    Ok(u32::from_le_bytes(bytes.get(offset..offset + 4).context("truncated Epic file")?.try_into()?))
}
fn inflate(data: &[u8], limit: usize) -> Result<Vec<u8>> {
    let mut out = Vec::new();
    flate2::read::ZlibDecoder::new(data).take(limit as u64 + 1).read_to_end(&mut out)?;
    ensure!(out.len() <= limit, "Epic file expands too far");
    Ok(out)
}

fn manifest(mut bytes: Vec<u8>) -> Result<DownloadManifest> {
    if bytes.starts_with(&0x44BE_C00Cu32.to_le_bytes()) {
        let header = u32_at(&bytes, 4)? as usize;
        let unpacked = u32_at(&bytes, 8)? as usize;
        let stored = u32_at(&bytes, 12)? as usize;
        ensure!(
            header == 41 && unpacked <= MANIFEST_LIMIT && stored == bytes.len().saturating_sub(header),
            "invalid Epic manifest header"
        );
        let flags = *bytes.get(36).context("truncated manifest")?;
        ensure!(flags <= 1, "unsupported manifest storage");
        let body = if flags == 1 { inflate(&bytes[header..], MANIFEST_LIMIT)? } else { bytes[header..].to_vec() };
        ensure!(body.len() == unpacked && Sha1::digest(&body).as_slice() == &bytes[16..36], "manifest checksum failed");
        // Bound section counts before handing the payload to the upstream parser.
        let mut pos = 0;
        for section in 0..4 {
            let size = u32_at(&body, pos)? as usize;
            ensure!(
                size >= 5 && pos.checked_add(size).is_some_and(|end| end <= body.len()),
                "invalid manifest section"
            );
            if section != 0 {
                let minimum = match section {
                    1 => 41,
                    2 => 33,
                    _ => 8,
                };
                ensure!(u32_at(&body, pos + 5)? as usize <= size / minimum, "invalid manifest item count");
            }
            pos += size;
        }
        bytes.truncate(header);
        bytes[36] = 0;
        bytes[12..16].copy_from_slice(&(unpacked as u32).to_le_bytes());
        bytes.extend_from_slice(&body);
    }
    DownloadManifest::parse(bytes).context("unsupported Epic manifest")
}

fn chunk(bytes: &[u8]) -> Result<Vec<u8>> {
    ensure!(u32_at(bytes, 0)? == 0xB1FE_3AA2, "invalid Epic chunk");
    let version = u32_at(bytes, 4)?;
    let header = u32_at(bytes, 8)? as usize;
    let size = u32_at(bytes, 12)? as usize;
    let minimum = match version {
        1 => 41,
        2 => 62,
        3 => 66,
        _ => bail!("unsupported chunk version"),
    };
    ensure!(header >= minimum && header <= bytes.len() && size == bytes.len() - header, "invalid chunk length");
    let flags = *bytes.get(40).context("truncated chunk")?;
    ensure!(flags <= 1, "encrypted chunk unsupported");
    let data = if flags == 1 { inflate(&bytes[header..], CHUNK_LIMIT)? } else { bytes[header..].to_vec() };
    if version >= 3 {
        ensure!(u32_at(bytes, 62)? as usize == data.len(), "chunk size mismatch");
    }
    Ok(data)
}

pub(crate) fn safe_path(name: &str) -> Result<String> {
    ensure!(
        !name.is_empty()
            && !name.starts_with(['/', '\\'])
            && !name.chars().any(|c| c.is_control() || ":<>\"|?*".contains(c)),
        "invalid file path"
    );
    let name = name.replace('\\', "/");
    for part in name.split('/') {
        ensure!(!part.is_empty() && part != "." && part != ".." && !part.ends_with(['.', ' ']), "invalid file path");
        let stem = part.split('.').next().unwrap_or_default().to_ascii_uppercase();
        ensure!(
            !matches!(stem.as_str(), "CON" | "PRN" | "AUX" | "NUL")
                && !(stem.len() == 4
                    && (stem.starts_with("COM") || stem.starts_with("LPT"))
                    && stem.as_bytes()[3].is_ascii_digit()),
            "reserved file name"
        );
    }
    Ok(name)
}

fn candidate(path: &str) -> bool {
    let ext = crate::ingest::ext_of(path);
    if matches!(ext.as_str(), "uasset" | "uexp" | "ubulk" | "uptnl") {
        return true;
    }
    if matches!(ext.as_str(), "umap" | "uexp" | "ubulk" | "uptnl" | "uplugin" | "uproject") {
        return false;
    }
    if path
        .split('/')
        .any(|p| matches!(p.to_ascii_lowercase().as_str(), "binaries" | "intermediate" | "source" | "config"))
    {
        return false;
    }
    matches!(
        hoard_core::AssetKind::from_ext(&ext),
        hoard_core::AssetKind::Texture
            | hoard_core::AssetKind::Vector
            | hoard_core::AssetKind::Audio
            | hoard_core::AssetKind::Model
            | hoard_core::AssetKind::Animation
            | hoard_core::AssetKind::Font
            | hoard_core::AssetKind::Material
            | hoard_core::AssetKind::Video
    ) || matches!(ext.as_str(), "bin" | "mtl" | "txt" | "md" | "pdf" | "license")
}

pub(super) async fn pack(
    build: &Build,
    staging: &Path,
    max_bytes: u64,
    cancel: &CancellationToken,
) -> Result<(usize, usize)> {
    wizard::phase("manifest");
    let mut parsed = None;
    for point in &build.distribution_points {
        ensure!(!cancel.is_cancelled(), "canceled"); // spelling: allow (Tokio API)
        if let Ok(data) = bytes(&point.manifest_url, MANIFEST_LIMIT, cancel).await {
            parsed = crate::heavy::run("fab-manifest", move || manifest(data)).await?.ok();
            if parsed.is_some() {
                break;
            }
        }
    }
    let manifest = parsed.context("no valid Fab manifest")?;
    let total = manifest
        .file_manifest_list
        .iter()
        .try_fold(0u128, |n, f| f.file_chunk_parts.iter().try_fold(n, |n, p| n.checked_add(p.size)))
        .context("size overflow")?;
    ensure!(total <= u128::from(max_bytes), "Fab pack exceeds the library import limit");
    let chunks = tempfile::tempdir_in(staging.parent().context("missing staging parent")?)?;
    let mut downloaded = HashSet::new();
    let mut paths = HashSet::new();
    let mut kept = 0;
    let mut skipped = 0;
    let mut support = Vec::new();
    let mut documents = Vec::new();
    let mut needs_editor = false;
    for (index, file) in manifest.file_manifest_list.iter().enumerate() {
        wizard::update(|p| {
            p.phase = "download".into();
            p.file = Some(file.filename.clone());
            p.files_done = index;
            p.files_total = manifest.file_manifest_list.len();
        });
        ensure!(!cancel.is_cancelled(), "canceled"); // spelling: allow (Tokio API)
        let path = safe_path(&file.filename)?;
        ensure!(paths.insert(path.to_ascii_lowercase()), "duplicate manifest file path");
        if !candidate(&path) {
            skipped += 1;
            wizard::update(|p| p.files_done = index + 1);
            continue;
        }
        let destination = staging.join(&path);
        tokio::fs::create_dir_all(destination.parent().context("missing parent")?).await?;
        let mut output = tokio::fs::OpenOptions::new().create_new(true).write(true).open(&destination).await?;
        let mut checksum = Sha1::new();
        for part in &file.file_chunk_parts {
            ensure!(!cancel.is_cancelled(), "canceled"); // spelling: allow (Tokio API)
            ensure!(part.guid.len() == 32 && part.guid.bytes().all(|b| b.is_ascii_hexdigit()), "invalid chunk ID");
            let cached = chunks.path().join(&part.guid);
            if !downloaded.contains(&part.guid) {
                let data = get_chunk(&manifest, build, &part.guid, cancel).await?;
                tokio::fs::write(&cached, data).await?;
                downloaded.insert(part.guid.clone());
            }
            let data = tokio::fs::read(&cached).await?;
            let start = usize::try_from(part.offset)?;
            let end = start.checked_add(usize::try_from(part.size)?).context("chunk offset overflow")?;
            let data = data.get(start..end).context("chunk part outside data")?;
            checksum.update(data);
            output.write_all(data).await?;
        }
        output.flush().await?;
        drop(output);
        ensure!(format!("{:x}", checksum.finalize()).eq_ignore_ascii_case(&file.file_hash), "Fab file checksum failed");
        if crate::ingest::ext_of(&path) == "uasset" {
            wizard::phase("inspect");
            let local = destination.clone();
            let outcome = crate::heavy::run("fab-portable", move || {
                let package = hoard_unreal::read(&local)?;
                if std::fs::metadata(&local)?.len() > 512 * 1024 * 1024 {
                    return Ok::<_, anyhow::Error>(if crate::extract::editor_can_export(package.class.as_deref()) {
                        1
                    } else {
                        3
                    });
                }
                let data = std::fs::read(local)?;
                if matches!(package.class.as_deref(), Some("Skeleton" | "PhysicsAsset" | "SkeletalMeshLODSettings")) {
                    return Ok::<_, anyhow::Error>(2);
                }
                Ok(match hoard_unreal::convert::convert(&data, &package) {
                    hoard_unreal::convert::Outcome::Converted { .. } => 0,
                    hoard_unreal::convert::Outcome::NeedsEditor(_) | hoard_unreal::convert::Outcome::Failed(_)
                        if crate::extract::editor_can_export(package.class.as_deref()) =>
                    {
                        1
                    }
                    _ => 3,
                })
            })
            .await?
            .unwrap_or(3);
            match outcome {
                1 => needs_editor = true,
                2 => {
                    support.push(destination);
                    wizard::update(|p| p.files_done = index + 1);
                    continue;
                }
                3 => {
                    tokio::fs::remove_file(&destination).await?;
                    skipped += 1;
                    wizard::update(|p| p.files_done = index + 1);
                    continue;
                }
                _ => {}
            }
        } else if matches!(crate::ingest::ext_of(&path).as_str(), "uexp" | "ubulk" | "uptnl") {
            support.push(destination);
            wizard::update(|p| p.files_done = index + 1);
            continue;
        }
        if matches!(crate::ingest::ext_of(&path).as_str(), "bin" | "txt" | "md" | "pdf" | "license") {
            documents.push(destination);
            wizard::update(|p| p.files_done = index + 1);
            continue;
        }
        kept += 1;
        wizard::update(|p| p.files_done = index + 1);
    }
    wizard::flush();
    if !needs_editor {
        for file in support {
            tokio::fs::remove_file(file).await?;
            skipped += 1;
        }
    }
    if kept == 0 {
        for file in documents {
            tokio::fs::remove_file(file).await?;
            skipped += 1;
        }
    }
    Ok((kept, skipped))
}

async fn get_chunk(
    manifest: &DownloadManifest,
    build: &Build,
    guid: &str,
    cancel: &CancellationToken,
) -> Result<Vec<u8>> {
    let hash = manifest.chunk_hash_list.get(guid).context("chunk hash missing")?;
    let group = manifest.data_group_list.get(guid).context("chunk group missing")?;
    let directory = match manifest.manifest_file_version {
        0..3 => "Chunks",
        3..6 => "ChunksV2",
        6..15 => "ChunksV3",
        _ => "ChunksV4",
    };
    for attempt in 0..3 {
        for base in &build.distribution_point_base_urls {
            let url = format!(
                "{}/{directory}/{group:02}/{hash:016X}_{}.chunk",
                base.trim_end_matches('/'),
                guid.to_ascii_uppercase()
            );
            if let Ok(raw) = bytes(&url, CHUNK_LIMIT, cancel).await {
                let decoded = crate::heavy::run("fab-chunk", move || chunk(&raw)).await?;
                if let Ok(data) = decoded {
                    if let Some(expected) = manifest.chunk_sha_list.as_ref().and_then(|all| all.get(guid))
                        && !format!("{:x}", Sha1::digest(&data)).eq_ignore_ascii_case(expected)
                    {
                        continue;
                    }
                    return Ok(data);
                }
            }
            ensure!(!cancel.is_cancelled(), "canceled"); // spelling: allow (Tokio API)
        }
        tokio::select! { () = cancel.cancelled() => bail!("canceled"), () = tokio::time::sleep(Duration::from_secs(2 * (attempt + 1))) => {} } // spelling: allow (Tokio API)
    }
    bail!("Fab chunk unavailable from every CDN")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn compressed_manifest_round_trip_and_checksum_rejection() {
        use egs_api::api::types::download_manifest::{FileChunkPart, FileManifestList};
        use std::collections::HashMap;
        let guid = "00000000000000000000000000000001".to_owned();
        let sha = format!("{:x}", Sha1::digest(b"portable"));
        let source = DownloadManifest {
            file_manifest_list: vec![FileManifestList {
                filename: "Content/Rock.png".into(),
                file_hash: sha.clone(),
                file_chunk_parts: vec![FileChunkPart { guid: guid.clone(), offset: 0, size: 8, link: None }],
            }],
            chunk_hash_list: HashMap::from([(guid.clone(), 1)]),
            chunk_sha_list: Some(HashMap::from([(guid.clone(), sha.clone())])),
            data_group_list: HashMap::from([(guid.clone(), 0)]),
            chunk_filesize_list: HashMap::from([(guid.clone(), 8)]),
            custom_fields: Some(HashMap::new()),
            app_name_string: "HoardTest".into(),
            build_version_string: "fixture-1".into(),
            manifest_file_version: 18,
            ..DownloadManifest::default()
        };
        let mut bytes = source.to_vec();
        let parsed = manifest(bytes.clone()).unwrap();
        assert_eq!(parsed.app_name_string, "HoardTest");
        assert_eq!(parsed.build_version_string, "fixture-1");
        assert_eq!(parsed.file_manifest_list[0].filename, "Content/Rock.png");
        assert_eq!(parsed.file_manifest_list[0].file_hash, sha);
        assert_eq!(parsed.file_manifest_list[0].file_chunk_parts[0].guid, guid);
        bytes[16] ^= 1;
        assert!(manifest(bytes).is_err());
    }

    #[test]
    fn compressed_chunks_validate_their_declared_uncompressed_size() {
        use std::io::Write as _;
        let data = b"portable asset bytes";
        let mut encoder = flate2::write::ZlibEncoder::new(Vec::new(), flate2::Compression::default());
        encoder.write_all(data).unwrap();
        let compressed = encoder.finish().unwrap();
        let mut raw = vec![0; 66];
        raw[..4].copy_from_slice(&0xB1FE_3AA2u32.to_le_bytes());
        raw[4..8].copy_from_slice(&3u32.to_le_bytes());
        raw[8..12].copy_from_slice(&66u32.to_le_bytes());
        raw[12..16].copy_from_slice(&(compressed.len() as u32).to_le_bytes());
        raw[40] = 1;
        raw[62..66].copy_from_slice(&(data.len() as u32).to_le_bytes());
        raw.extend(compressed);
        assert_eq!(chunk(&raw).unwrap(), data);
        raw[62] += 1;
        assert!(chunk(&raw).is_err());
        assert!(inflate(&raw[66..], 3).is_err());
    }

    #[test]
    fn paths_cannot_escape_or_alias_windows_files() {
        for path in ["../secret", "/absolute", "C:\\secret", "x/../y", "x:ads", "NUL.txt", "folder./x", "a//b", "a/./b"]
        {
            assert!(safe_path(path).is_err(), "{path}");
        }
        assert_eq!(safe_path("Content\\Textures\\Rock.uasset").unwrap(), "Content/Textures/Rock.uasset");
    }
    #[test]
    fn engine_projects_and_levels_are_not_portable_candidates() {
        assert!(!candidate("Content/Maps/Demo.umap"));
        assert!(!candidate("Binaries/Win64/Plugin.dll"));
        assert!(!candidate("Source/Plugin.cpp"));
        assert!(candidate("Content/Rock.uasset"));
        assert!(candidate("Textures/Rock.png"));
        assert!(candidate("Models/Rock.glb"));
    }
    #[test]
    fn cdns_must_be_https_without_credentials_and_match_host_boundaries() {
        assert!(cdn_url("https://download.epicgames.com/path?signature=test").is_ok());
        for url in [
            "http://download.epicgames.com/x",
            "https://epicgames.com.evil.example/x",
            "https://127.0.0.1/x",
            "https://secret@download.epicgames.com/x",
        ] {
            assert!(cdn_url(url).is_err());
        }
    }
    #[test]
    fn truncated_chunks_and_excessive_expansion_are_rejected() {
        assert!(chunk(&[]).is_err());
        let mut raw = vec![0; 41];
        raw[..4].copy_from_slice(&0xB1FE_3AA2u32.to_le_bytes());
        raw[4..8].copy_from_slice(&1u32.to_le_bytes());
        raw[8..12].copy_from_slice(&100u32.to_le_bytes());
        assert!(chunk(&raw).is_err());
    }
}
