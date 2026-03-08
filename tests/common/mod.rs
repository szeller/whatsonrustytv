#![allow(dead_code)]

use std::sync::Mutex;

use anyhow::Result;
use async_trait::async_trait;
use serde::de::DeserializeOwned;

use whatsonrustytv::api::client::HttpClient;
use whatsonrustytv::api::tvmaze::{
  EmbeddedShow, ScheduleItem, TvMazeCountry, TvMazeNetwork, TvMazeShowDetails,
};
use whatsonrustytv::models::options::ShowOptions;
use whatsonrustytv::models::show::Show;

/// A fake HTTP client for testing that returns canned responses by URL pattern.
/// Patterns are matched longest-first to avoid ambiguous substring matches.
pub struct FakeHttpClient {
  responses: Mutex<Vec<(String, Result<String, String>)>>,
}

impl FakeHttpClient {
  pub fn new() -> Self {
    Self {
      responses: Mutex::new(Vec::new()),
    }
  }

  /// Register a successful JSON response for URLs containing the given pattern.
  pub fn on_url_containing(self, pattern: &str, json: &str) -> Self {
    self
      .responses
      .lock()
      .unwrap()
      .push((pattern.to_string(), Ok(json.to_string())));
    self
  }

  /// Register an error response for URLs containing the given pattern.
  pub fn on_url_containing_error(self, pattern: &str, error_msg: &str) -> Self {
    self
      .responses
      .lock()
      .unwrap()
      .push((pattern.to_string(), Err(error_msg.to_string())));
    self
  }
}

#[async_trait]
impl HttpClient for FakeHttpClient {
  async fn get_json<T: DeserializeOwned + Send>(&self, url: &str) -> Result<T> {
    let responses = self.responses.lock().unwrap();
    // Sort by descending pattern length to match most-specific pattern first.
    let mut sorted: Vec<_> = responses.iter().collect();
    sorted.sort_by(|a, b| b.0.len().cmp(&a.0.len()));
    for (pattern, result) in sorted {
      if url.contains(pattern.as_str()) {
        return match result {
          Ok(json) => Ok(serde_json::from_str(json)?),
          Err(msg) => Err(anyhow::anyhow!("{msg}")),
        };
      }
    }
    Err(anyhow::anyhow!(
      "No fake response registered for URL: {url}"
    ))
  }
}

/// Fluent builder for constructing test `Show` instances.
pub struct ShowBuilder {
  id: i64,
  name: String,
  show_type: String,
  language: Option<String>,
  genres: Vec<String>,
  network: String,
  summary: Option<String>,
  airtime: Option<String>,
  season: i32,
  number: i32,
}

impl Default for ShowBuilder {
  fn default() -> Self {
    Self {
      id: 1,
      name: "Test Show".to_string(),
      show_type: "Scripted".to_string(),
      language: Some("English".to_string()),
      genres: vec![],
      network: "HBO (US)".to_string(),
      summary: None,
      airtime: None,
      season: 1,
      number: 1,
    }
  }
}

impl ShowBuilder {
  pub fn new() -> Self {
    Self::default()
  }

  pub fn id(mut self, id: i64) -> Self {
    self.id = id;
    self
  }

  pub fn name(mut self, name: &str) -> Self {
    self.name = name.to_string();
    self
  }

  pub fn show_type(mut self, show_type: &str) -> Self {
    self.show_type = show_type.to_string();
    self
  }

  pub fn language(mut self, language: &str) -> Self {
    self.language = Some(language.to_string());
    self
  }

  pub fn genres(mut self, genres: Vec<&str>) -> Self {
    self.genres = genres.into_iter().map(String::from).collect();
    self
  }

  pub fn network(mut self, network: &str) -> Self {
    self.network = network.to_string();
    self
  }

  pub fn airtime(mut self, airtime: &str) -> Self {
    self.airtime = Some(airtime.to_string());
    self
  }

  pub fn season(mut self, season: i32) -> Self {
    self.season = season;
    self
  }

  pub fn number(mut self, number: i32) -> Self {
    self.number = number;
    self
  }

  pub fn build(self) -> Show {
    Show {
      id: self.id,
      name: self.name,
      show_type: self.show_type,
      language: self.language,
      genres: self.genres,
      network: self.network,
      summary: self.summary,
      airtime: self.airtime,
      season: self.season,
      number: self.number,
    }
  }
}

/// Create default `ShowOptions` suitable for testing.
pub fn default_show_options() -> ShowOptions {
  ShowOptions {
    date: "2026-02-22".to_string(),
    country: "US".to_string(),
    timezone: None,
    types: vec!["Scripted".to_string(), "Reality".to_string()],
    networks: vec!["HBO".to_string(), "Netflix".to_string()],
    genres: vec![],
    languages: vec!["English".to_string()],
    min_airtime: Some("18:00".to_string()),
    exclude_show_names: vec![],
  }
}

/// Load a fixture JSON file from `tests/fixtures/`.
pub fn load_fixture(name: &str) -> String {
  let path = format!("{}/tests/fixtures/{name}", env!("CARGO_MANIFEST_DIR"));
  std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("Failed to load fixture {name}: {e}"))
}

/// Fluent builder for constructing test `ScheduleItem` instances.
pub struct ScheduleItemBuilder {
  id: i64,
  airtime: Option<String>,
  season: Option<serde_json::Value>,
  number: Option<serde_json::Value>,
  show: Option<TvMazeShowDetails>,
  embedded: Option<EmbeddedShow>,
}

impl Default for ScheduleItemBuilder {
  fn default() -> Self {
    Self {
      id: 1,
      airtime: Some("21:00".to_string()),
      season: Some(serde_json::Value::Number(1.into())),
      number: Some(serde_json::Value::Number(1.into())),
      show: Some(TvMazeShowDetails {
        id: Some(100),
        name: Some("Test Show".to_string()),
        show_type: Some("Scripted".to_string()),
        language: Some("English".to_string()),
        genres: Some(vec!["Drama".to_string()]),
        network: Some(TvMazeNetwork {
          name: "HBO".to_string(),
          country: Some(TvMazeCountry {
            code: "US".to_string(),
          }),
        }),
        web_channel: None,
        summary: Some("A test show.".to_string()),
      }),
      embedded: None,
    }
  }
}

impl ScheduleItemBuilder {
  pub fn new() -> Self {
    Self::default()
  }

  pub fn id(mut self, id: i64) -> Self {
    self.id = id;
    self
  }

  pub fn airtime(mut self, airtime: &str) -> Self {
    self.airtime = Some(airtime.to_string());
    self
  }

  pub fn no_airtime(mut self) -> Self {
    self.airtime = Some(String::new());
    self
  }

  pub fn season(mut self, season: i32) -> Self {
    self.season = Some(serde_json::Value::Number(season.into()));
    self
  }

  pub fn number(mut self, number: i32) -> Self {
    self.number = Some(serde_json::Value::Number(number.into()));
    self
  }

  pub fn show_details(mut self, details: TvMazeShowDetails) -> Self {
    self.show = Some(details);
    self.embedded = None;
    self
  }

  pub fn embedded_show(mut self, details: TvMazeShowDetails) -> Self {
    self.embedded = Some(EmbeddedShow { show: details });
    self.show = None;
    self
  }

  pub fn no_show(mut self) -> Self {
    self.show = None;
    self.embedded = None;
    self
  }

  pub fn build(self) -> ScheduleItem {
    ScheduleItem {
      id: self.id,
      airtime: self.airtime,
      season: self.season,
      number: self.number,
      show: self.show,
      embedded: self.embedded,
    }
  }
}

/// Helper to build a `TvMazeShowDetails` for network shows.
pub fn network_show_details(
  id: i64,
  name: &str,
  show_type: &str,
  network_name: &str,
  country_code: &str,
) -> TvMazeShowDetails {
  TvMazeShowDetails {
    id: Some(id),
    name: Some(name.to_string()),
    show_type: Some(show_type.to_string()),
    language: Some("English".to_string()),
    genres: Some(vec!["Drama".to_string()]),
    network: Some(TvMazeNetwork {
      name: network_name.to_string(),
      country: Some(TvMazeCountry {
        code: country_code.to_string(),
      }),
    }),
    web_channel: None,
    summary: None,
  }
}

/// Helper to build a `TvMazeShowDetails` for streaming/web shows.
pub fn web_show_details(id: i64, name: &str, channel_name: &str) -> TvMazeShowDetails {
  TvMazeShowDetails {
    id: Some(id),
    name: Some(name.to_string()),
    show_type: Some("Scripted".to_string()),
    language: Some("English".to_string()),
    genres: Some(vec!["Drama".to_string()]),
    network: None,
    web_channel: Some(TvMazeNetwork {
      name: channel_name.to_string(),
      country: None,
    }),
    summary: None,
  }
}
