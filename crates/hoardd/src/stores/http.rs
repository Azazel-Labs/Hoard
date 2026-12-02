//! Bounded requests. Neither credentials nor signed URLs are included in errors.
use super::Store;
use anyhow::{Context, Result, bail, ensure};
use reqwest::{Client, Url};
use serde_json::Value;
use std::{path::Path, time::Duration};
use tokio::io::AsyncWriteExt as _;

pub(super) fn url(store: Store, raw: &str, api: bool) -> Result<Url> {
    let url = Url::parse(raw).map_err(|_| anyhow::anyhow!("invalid store address"))?;
    let host = url.host_str().context("missing store host")?;
    let hosts: &[&str] = if api {
        match store {
            Store::Itch => &["api.itch.io"],
            Store::Polyhaven => &["api.polyhaven.com"],
            Store::Ambientcg => &["ambientcg.com"],
            Store::Blenderkit => &["www.blendkit.com", "www.blenderkit.com"],
            Store::Unity => &[],
        }
    } else {
        match store {
            Store::Itch => &["itch.io", "itch.zone", "hwcdn.net", "cloudfront.net"],
            Store::Polyhaven => &["polyhaven.org", "polyhaven.com"],
            Store::Ambientcg => &["ambientcg.com", "ambientcg.org", "acg-download.struffelproductions.com"],
            Store::Blenderkit => &["blendkit.com", "blenderkit.com", "amazonaws.com", "b-cdn.net", "cloudfront.net"],
            Store::Unity => &[],
        }
    };
    ensure!(
        url.scheme() == "https"
            && url.username().is_empty()
            && url.password().is_none()
            && url.port().is_none()
            && hosts.iter().any(|h| host == *h || (!api && host.ends_with(&format!(".{h}")))),
        "unexpected store address"
    );
    Ok(url)
}

pub(super) fn client() -> Result<Client> {
    Ok(Client::builder()
        .user_agent(concat!("Hoard/", env!("CARGO_PKG_VERSION")))
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(20))
        .timeout(Duration::from_secs(300))
        .build()?)
}

pub(super) async fn json(store: Store, raw: &str, token: &str) -> Result<Value> {
    let mut request = client()?.get(url(store, raw, true)?).timeout(Duration::from_secs(60));
    if !token.is_empty() {
        request = request.bearer_auth(token);
    }
    let mut response = request.send().await.map_err(|_| anyhow::anyhow!("store request failed"))?;
    ensure!(response.status().is_success(), "store refused request ({})", response.status().as_u16());
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await.map_err(|_| anyhow::anyhow!("store response interrupted"))? {
        ensure!(bytes.len() + chunk.len() <= 64 << 20, "store response too large");
        bytes.extend_from_slice(&chunk);
    }
    let value: Value = serde_json::from_slice(&bytes).context("invalid store response")?;
    ensure!(value.get("errors").is_none(), "store refused request");
    Ok(value)
}

/// Send a token only to the API, never to a CDN, checking each redirect before following it.
pub(super) async fn download(
    store: Store,
    raw: &str,
    token: &str,
    path: &Path,
    left: &mut u64,
    size: Option<u64>,
) -> Result<()> {
    let client = client()?;
    let mut target = url(store, raw, false)?;
    for _ in 0..8 {
        let mut request = client.get(target.clone());
        if !token.is_empty() && url(store, target.as_str(), true).is_ok() {
            request = request.bearer_auth(token);
        }
        let mut response = request.send().await.map_err(|_| anyhow::anyhow!("store download failed"))?;
        if response.status().is_redirection() {
            let location = response.headers().get(reqwest::header::LOCATION).context("missing redirect")?.to_str()?;
            target =
                url(store, target.join(location).map_err(|_| anyhow::anyhow!("invalid redirect"))?.as_str(), false)?;
            continue;
        }
        ensure!(response.status().is_success(), "store download refused ({})", response.status().as_u16());
        ensure!(response.content_length().is_none_or(|n| n <= *left), "store download exceeds pack size limit");
        let mut file = tokio::fs::File::create(path).await?;
        let mut written = 0;
        while let Some(chunk) = response.chunk().await.map_err(|_| anyhow::anyhow!("store download interrupted"))? {
            *left = left.checked_sub(chunk.len() as u64).context("store download exceeds pack size limit")?;
            written += chunk.len() as u64;
            super::wizard::bytes(chunk.len());
            file.write_all(&chunk).await?;
        }
        file.flush().await?;
        ensure!(size.is_none_or(|n| n == written), "store download size mismatch");
        return Ok(());
    }
    bail!("too many store redirects")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn credentials_and_redirects_are_confined_to_store_hosts() {
        for s in [
            "http://api.itch.io/profile",
            "https://api.itch.io.evil.test/",
            "https://127.0.0.1/",
            "https://name@api.itch.io/",
            "https://api.itch.io:444/",
        ] {
            assert!(url(Store::Itch, s, true).is_err());
        }
        assert!(url(Store::Itch, "https://w3g3a5v6.ssl.hwcdn.net/file?signature=secret", false).is_ok());
        assert!(url(Store::Itch, "https://w3g3a5v6.ssl.hwcdn.net/file", true).is_err());
        assert!(url(Store::Polyhaven, "https://dl.polyhaven.org/file/model.glb", false).is_ok());
        assert!(url(Store::Polyhaven, "https://dl.polyhaven.org.evil.test/file", false).is_err());
    }
}
