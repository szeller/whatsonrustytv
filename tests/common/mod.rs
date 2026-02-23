#![allow(dead_code)]

use whatsonrustytv::models::options::ShowOptions;
use whatsonrustytv::models::show::Show;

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
