use anyhow::{Context, Result};
use serde::Deserialize;
use std::path::Path;

use crate::cli::CliArgs;
use crate::models::options::ShowOptions;
use crate::utils::date::today_date;

/// Application configuration loaded from config.json.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AppConfig {
  #[serde(default = "default_country")]
  pub country: String,
  pub timezone: Option<String>,
  #[serde(default)]
  pub types: Vec<String>,
  #[serde(default)]
  pub networks: Vec<String>,
  #[serde(default)]
  pub genres: Vec<String>,
  #[serde(default)]
  pub languages: Vec<String>,
  #[serde(default = "default_min_airtime")]
  pub min_airtime: String,
  #[serde(default)]
  pub show_name_filter: Vec<String>,
  pub slack: Option<SlackConfig>,
}

/// Slack configuration.
#[derive(Debug, Clone, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SlackConfig {
  pub token: String,
  pub channel_id: String,
  #[serde(default = "default_slack_username")]
  pub username: String,
  pub icon_emoji: Option<String>,
}

fn default_slack_username() -> String {
  "WhatsOnTV".to_string()
}

fn default_country() -> String {
  "US".to_string()
}

fn default_min_airtime() -> String {
  "18:00".to_string()
}

impl Default for AppConfig {
  fn default() -> Self {
    Self {
      country: default_country(),
      timezone: None,
      types: Vec::new(),
      networks: Vec::new(),
      genres: Vec::new(),
      languages: Vec::new(),
      min_airtime: default_min_airtime(),
      show_name_filter: Vec::new(),
      slack: None,
    }
  }
}

/// Resolve Slack config from `AppConfig`, with env var overrides.
/// `SLACK_TOKEN` overrides `config.slack.token`.
/// `SLACK_CHANNEL` overrides `config.slack.channel_id`.
pub fn resolve_slack_config(config: &AppConfig) -> Result<SlackConfig> {
  let base = config
    .slack
    .clone()
    .context("No Slack configuration found in config.json")?;

  let token = std::env::var("SLACK_TOKEN").unwrap_or(base.token);
  let channel_id = std::env::var("SLACK_CHANNEL").unwrap_or(base.channel_id);

  Ok(SlackConfig {
    token,
    channel_id,
    username: base.username,
    icon_emoji: base.icon_emoji,
  })
}

/// Load config from a JSON file. Returns default config if file doesn't exist.
pub fn load_config(path: &str) -> Result<AppConfig> {
  let path = Path::new(path);
  if !path.exists() {
    tracing::debug!(
      "Config file not found at {}, using defaults",
      path.display()
    );
    return Ok(AppConfig::default());
  }

  let contents = std::fs::read_to_string(path)
    .with_context(|| format!("Failed to read config file: {}", path.display()))?;

  let config: AppConfig = serde_json::from_str(&contents)
    .with_context(|| format!("Failed to parse config file: {}", path.display()))?;

  Ok(config)
}

/// Determine the config file path from environment or default.
pub fn config_file_path() -> String {
  std::env::var("CONFIG_FILE").unwrap_or_else(|_| "config.json".to_string())
}

/// Merge CLI args with config file to produce `ShowOptions`.
/// CLI values override config when non-empty.
pub fn merge_options(config: &AppConfig, args: &CliArgs) -> ShowOptions {
  let date = args
    .date
    .clone()
    .unwrap_or_else(|| today_date(config.timezone.as_deref()));

  let country = if args.country == "US" {
    config.country.clone()
  } else {
    args.country.clone()
  };

  let types = if args.types.is_empty() {
    config.types.clone()
  } else {
    args.types.clone()
  };

  let networks = if args.networks.is_empty() {
    config.networks.clone()
  } else {
    args.networks.clone()
  };

  let genres = if args.genres.is_empty() {
    config.genres.clone()
  } else {
    args.genres.clone()
  };

  let languages = if args.languages.is_empty() {
    config.languages.clone()
  } else {
    args.languages.clone()
  };

  let min_airtime = args
    .min_airtime
    .clone()
    .or_else(|| Some(config.min_airtime.clone()));

  let exclude_show_names = config.show_name_filter.clone();

  ShowOptions {
    date,
    country,
    timezone: config.timezone.clone(),
    types,
    networks,
    genres,
    languages,
    min_airtime,
    exclude_show_names,
  }
}
