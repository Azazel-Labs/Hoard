//! The Unreal exporter shared by the CLI and the server's managed worker.
use anyhow::{Context, Result, ensure};
use hoard_core::{SearchQuery, SearchResult};
pub mod unreal_worker;

pub struct Client {
    base: String,
    token: Option<String>,
    http: reqwest::Client,
}
impl std::fmt::Debug for Client {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Client").field("base", &self.base).finish_non_exhaustive()
    }
}
impl Client {
    pub fn new(base: &str, token: Option<String>) -> Result<Self> {
        Ok(Self {
            base: base.trim_end_matches('/').into(),
            token,
            http: reqwest::Client::builder()
                .connect_timeout(std::time::Duration::from_secs(10))
                .redirect(reqwest::redirect::Policy::none())
                .build()?,
        })
    }
    fn url(&self, path: &str) -> String {
        format!("{}{path}", self.base)
    }
    fn auth(&self, req: reqwest::RequestBuilder) -> reqwest::RequestBuilder {
        if let Some(token) = &self.token { req.bearer_auth(token) } else { req }
    }
    async fn json<T: serde::de::DeserializeOwned>(&self, req: reqwest::RequestBuilder) -> Result<T> {
        let response = self.auth(req).send().await.context("Unreal worker could not reach Hoard")?;
        ensure!(response.status().is_success(), "Hoard returned {}", response.status());
        Ok(response.json().await?)
    }
    async fn search(&self, q: &SearchQuery) -> Result<SearchResult> {
        self.json(self.http.get(self.url("/api/assets")).query(&[
            ("pack", q.pack.clone().unwrap_or_default()),
            ("limit", q.limit.unwrap_or(500).to_string()),
            ("offset", q.offset.unwrap_or_default().to_string()),
            ("sort", "old".into()),
            ("facets", "false".into()),
        ]))
        .await
    }
}
