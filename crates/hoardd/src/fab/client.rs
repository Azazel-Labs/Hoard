//! The small part of Epic/Fab's protocol needed for owned-library imports. Response bodies and URLs containing
//! signed credentials are deliberately never included in errors.
use anyhow::{Context, Result, bail, ensure};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};
use std::collections::HashSet;
use std::time::Duration;
use tokio_util::sync::CancellationToken;

pub(super) const LOGIN: &str = "https://www.epicgames.com/id/login?redirectUrl=https%3A%2F%2Fwww.epicgames.com%2Fid%2Fapi%2Fredirect%3FclientId%3D34a02cf8f4414e29b15921876da36f9a%26responseType%3Dcode";
const TOKEN: &str = "https://account-public-service-prod03.ol.epicgames.com/account/api/oauth/token";

#[derive(Clone, Serialize, Deserialize)]
pub(super) struct Session {
    pub(super) access_token: String,
    pub(super) refresh_token: String,
    pub(super) account_id: String,
    pub(super) display_name: String,
    pub(super) expires_at: i64,
}

pub(super) fn authorization_code(input: &str) -> Result<String> {
    let input = input.trim();
    ensure!(input.len() <= 8192, "invalid code");
    let code = if input.starts_with('{') {
        let value: Value = serde_json::from_str(input).map_err(|_| anyhow::anyhow!("invalid code"))?;
        value.get("authorizationCode").and_then(Value::as_str).context("invalid code")?.to_owned()
    } else if input.starts_with("https://") {
        let url = reqwest::Url::parse(input).map_err(|_| anyhow::anyhow!("invalid code"))?;
        ensure!(
            url.host_str() == Some("localhost")
                && url.path() == "/launcher/authorized"
                && url.username().is_empty()
                && url.password().is_none(),
            "invalid code"
        );
        let codes: Vec<_> = url.query_pairs().filter(|(k, _)| k == "code").collect();
        ensure!(codes.len() == 1, "invalid code");
        codes[0].1.to_string()
    } else {
        input.to_owned()
    };
    ensure!(
        (16..=512).contains(&code.len()) && code.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_' || b == b'-'),
        "invalid code"
    );
    Ok(code)
}

fn http() -> Result<reqwest::Client> {
    Ok(reqwest::Client::builder()
        .https_only(true)
        .redirect(reqwest::redirect::Policy::none())
        .connect_timeout(Duration::from_secs(15))
        .timeout(Duration::from_secs(60))
        .user_agent("UELauncher/17.0.1-37584233+++Portal+Release-Live Windows/10.0.19043.1.0.64bit")
        .build()?)
}

async fn json_response(request: reqwest::RequestBuilder) -> Result<Value> {
    let mut res = request.send().await.map_err(|_| anyhow::anyhow!("Fab request failed"))?;
    ensure!(res.status().is_success(), "Fab request refused ({})", res.status().as_u16());
    let mut body = Vec::new();
    while let Some(chunk) = res.chunk().await.map_err(|_| anyhow::anyhow!("Fab response interrupted"))? {
        ensure!(body.len() + chunk.len() <= 16 * 1024 * 1024, "Fab response too large");
        body.extend_from_slice(&chunk);
    }
    serde_json::from_slice(&body).map_err(|_| anyhow::anyhow!("Fab response not understood"))
}

pub(super) async fn exchange(grant: &str, credential: &str) -> Result<Session> {
    let mut form = reqwest::Url::parse("https://localhost/")?;
    form.query_pairs_mut().extend_pairs([
        ("grant_type", grant),
        (if grant == "refresh_token" { "refresh_token" } else { "code" }, credential),
        ("token_type", "eg1"),
    ]);
    // Epic's public launcher client, as used by the documented community login flow; not a Hoard secret.
    let value = json_response(
        http()?
            .post(TOKEN)
            .basic_auth("34a02cf8f4414e29b15921876da36f9a", Some("daafbccc737745039dffe53d94fc76cf"))
            .header("Content-Type", "application/x-www-form-urlencoded")
            .body(form.query().unwrap_or_default().to_owned()),
    )
    .await?;
    let string = |key| {
        value
            .get(key)
            .and_then(Value::as_str)
            .filter(|s| !s.is_empty())
            .map(str::to_owned)
            .context("incomplete Epic session")
    };
    let account_id = string("account_id")?;
    ensure!(identifier(&account_id), "invalid Epic account ID");
    Ok(Session {
        access_token: string("access_token")?,
        refresh_token: string("refresh_token")?,
        account_id,
        display_name: value.get("displayName").and_then(Value::as_str).unwrap_or("Epic account").to_owned(),
        expires_at: super::now()
            + value.get("expires_in").and_then(Value::as_i64).filter(|n| *n > 0).context("missing expiry")?,
    })
}

fn identifier(s: &str) -> bool {
    !s.is_empty() && s.len() <= 256 && s.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-' || b == b'_')
}

/// An Epic website session can be established from this short-lived code. Never log or persist it.
pub(super) async fn website_code(session: &Session) -> Result<String> {
    let value = json_response(
        http()?
            .get("https://account-public-service-prod03.ol.epicgames.com/account/api/oauth/exchange")
            .bearer_auth(&session.access_token),
    )
    .await?;
    value
        .get("code")
        .and_then(Value::as_str)
        .filter(|s| identifier(s))
        .map(str::to_owned)
        .context("Epic did not issue a website code")
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Item {
    pub(super) asset_id: String,
    pub(super) asset_namespace: String,
    pub(super) title: String,
    #[serde(default)]
    pub(super) description: String,
    #[serde(default)]
    pub(super) url: String,
    pub(super) project_versions: Option<Vec<Version>>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Version {
    pub(super) artifact_id: String,
    #[serde(default)]
    engine_versions: Option<Vec<String>>,
}
impl Item {
    pub(super) fn latest(&self) -> Option<&Version> {
        self.project_versions.as_ref()?.iter().filter(|v| identifier(&v.artifact_id)).max_by_key(|v| {
            v.engine_versions.iter().flatten().filter_map(|v| engine_version(v)).max().unwrap_or_default()
        })
    }
}
fn engine_version(s: &str) -> Option<(u32, u32)> {
    let s = s.strip_prefix("UE_").unwrap_or(s);
    let mut parts = s.split('.');
    Some((parts.next()?.parse().ok()?, parts.next()?.parse().ok()?))
}

pub(super) async fn library(session: &Session, cancel: &CancellationToken) -> Result<Vec<Item>> {
    let http = http()?;
    let mut cursor = None::<String>;
    let mut seen = HashSet::new();
    let mut ids = HashSet::new();
    let mut items = Vec::new();
    loop {
        ensure!(!cancel.is_cancelled(), "canceled"); // spelling: allow (Tokio API)
        let mut url =
            reqwest::Url::parse(&format!("https://www.fab.com/e/accounts/{}/ue/library", session.account_id))?;
        url.query_pairs_mut().append_pair("count", "100");
        if let Some(c) = &cursor {
            url.query_pairs_mut().append_pair("cursor", c);
        }
        let page = json_response(http.get(url).bearer_auth(&session.access_token)).await?;
        let rows: Vec<Item> = serde_json::from_value(page.get("results").context("missing Fab library")?.clone())
            .map_err(|_| anyhow::anyhow!("invalid Fab library"))?;
        for item in rows {
            ensure!(identifier(&item.asset_id) && identifier(&item.asset_namespace), "invalid Fab item ID");
            if ids.insert((item.asset_namespace.clone(), item.asset_id.clone())) {
                items.push(item);
            }
        }
        cursor = page.pointer("/cursors/next").and_then(Value::as_str).filter(|c| !c.is_empty()).map(str::to_owned);
        let Some(next) = &cursor else { break };
        ensure!(next.len() < 4096 && seen.len() < 10_000 && seen.insert(next.clone()), "invalid Fab pagination");
    }
    Ok(items)
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Build {
    #[serde(rename = "buildVersion")]
    pub(super) version: String,
    pub(super) distribution_point_base_urls: Vec<String>,
    pub(super) distribution_points: Vec<Point>,
}
#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub(super) struct Point {
    pub(super) manifest_url: String,
}

pub(super) async fn manifest(session: &Session, item: &Item, artifact: &str) -> Result<Build> {
    ensure!(identifier(artifact), "invalid artifact ID");
    let value = json_response(
        http()?
            .post(format!("https://www.fab.com/e/artifacts/{artifact}/manifest"))
            .bearer_auth(&session.access_token)
            .json(&json!({"item_id": item.asset_id, "namespace": item.asset_namespace, "platform": "Windows"})),
    )
    .await?;
    let builds: Vec<Build> =
        serde_json::from_value(value.get("downloadInfo").context("missing download info")?.clone())
            .map_err(|_| anyhow::anyhow!("invalid download info"))?;
    if let Some(build) = builds.into_iter().next() {
        return Ok(build);
    }
    bail!("no downloadable build")
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn accepts_epic_json_code_and_redirect_without_echoing_secrets() {
        let code = "0123456789abcdef0123456789abcdef";
        assert_eq!(authorization_code(code).unwrap(), code);
        assert_eq!(
            authorization_code(
                &json!({"warning":"private", "authorizationCode": code, "exchangeCode":null}).to_string()
            )
            .unwrap(),
            code
        );
        assert_eq!(authorization_code(&format!("https://localhost/launcher/authorized?code={code}")).unwrap(), code);
        for bad in
            ["{\"authorizationCode\":null}", "https://evil.example/?code=secret", "a?code=secret", "{\"secret\":"]
        {
            let error = authorization_code(bad).unwrap_err().to_string();
            assert!(!error.contains("secret"));
        }
    }
    #[test]
    fn engine_versions_sort_numerically() {
        assert!(engine_version("UE_5.10") > engine_version("5.9"));
        assert_eq!(engine_version("not a version"), None);
    }
}
