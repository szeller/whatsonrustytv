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
    let response = self.client.get(url).send().await?;
    let data = response.json::<T>().await?;
    Ok(data)
  }
}
