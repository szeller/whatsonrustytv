use anyhow::Result;
use async_trait::async_trait;
use serde::de::DeserializeOwned;

/// Abstraction over HTTP GET requests for testability.
#[async_trait]
pub trait HttpClient: Send + Sync {
  async fn get_json<T: DeserializeOwned + Send>(&self, url: &str) -> Result<T>;
}

/// Production HTTP client using reqwest.
pub struct ReqwestClient {
  client: reqwest::Client,
}

impl Default for ReqwestClient {
  fn default() -> Self {
    Self {
      client: reqwest::Client::new(),
    }
  }
}

impl ReqwestClient {
  pub fn new() -> Self {
    Self::default()
  }
}

#[async_trait]
impl HttpClient for ReqwestClient {
  async fn get_json<T: DeserializeOwned + Send>(&self, url: &str) -> Result<T> {
    tracing::debug!(url, "Fetching JSON");
    let start = std::time::Instant::now();
    let response = self.client.get(url).send().await?;
    let status = response.status();
    let content_length = response.content_length();
    let body = response.text().await?;
    let elapsed = start.elapsed();
    tracing::debug!(
      %status,
      content_length,
      body_bytes = body.len(),
      elapsed_ms = u64::try_from(elapsed.as_millis()).unwrap_or(u64::MAX),
      "API response received"
    );
    if !status.is_success() {
      anyhow::bail!("HTTP {status} from {url}");
    }
    let data = serde_json::from_str(&body)?;
    Ok(data)
  }
}
