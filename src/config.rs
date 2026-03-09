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
/// Falls back to env-var-only config if no slack section in config.json.
pub fn resolve_slack_config(config: &AppConfig) -> Result<SlackConfig> {
  match &config.slack {
    Some(base) => {
      let token = std::env::var("SLACK_TOKEN").unwrap_or_else(|_| base.token.clone());
      let channel_id = std::env::var("SLACK_CHANNEL").unwrap_or_else(|_| base.channel_id.clone());
      Ok(SlackConfig {
        token,
        channel_id,
        username: base.username.clone(),
        icon_emoji: base.icon_emoji.clone(),
      })
    }
    None => resolve_slack_config_from_env(),
  }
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

/// Load config from the `APP_CONFIG` environment variable (JSON string).
/// Falls back to `AppConfig::default()` if the env var is missing or invalid.
pub fn load_config_from_env() -> AppConfig {
  if let Ok(json) = std::env::var("APP_CONFIG") {
    serde_json::from_str(&json).unwrap_or_else(|e| {
      tracing::warn!("Failed to parse APP_CONFIG: {e}, using defaults");
      AppConfig::default()
    })
  } else {
    tracing::debug!("APP_CONFIG not set, using defaults");
    AppConfig::default()
  }
}

/// Build [`ShowOptions`] directly from config (no CLI args).
/// Used by Lambda handler where there are no CLI arguments.
pub fn options_from_config(config: &AppConfig, date: Option<&str>) -> ShowOptions {
  let date = date.map_or_else(
    || today_date(config.timezone.as_deref()),
    ToString::to_string,
  );

  ShowOptions {
    date,
    country: config.country.clone(),
    timezone: config.timezone.clone(),
    types: config.types.clone(),
    networks: config.networks.clone(),
    genres: config.genres.clone(),
    languages: config.languages.clone(),
    min_airtime: Some(config.min_airtime.clone()),
    exclude_show_names: config.show_name_filter.clone(),
  }
}

/// Resolve Slack config purely from environment variables.
/// Required: `SLACK_TOKEN`, `SLACK_CHANNEL`.
/// Optional: `SLACK_USERNAME` (default: `WhatsOnTV`), `SLACK_ICON_EMOJI`.
pub fn resolve_slack_config_from_env() -> Result<SlackConfig> {
  let token =
    std::env::var("SLACK_TOKEN").context("SLACK_TOKEN environment variable is required")?;
  let channel_id =
    std::env::var("SLACK_CHANNEL").context("SLACK_CHANNEL environment variable is required")?;
  let username = std::env::var("SLACK_USERNAME").unwrap_or_else(|_| "WhatsOnTV".to_string());
  let icon_emoji = std::env::var("SLACK_ICON_EMOJI").ok();

  Ok(SlackConfig {
    token,
    channel_id,
    username,
    icon_emoji,
  })
}

/// Merge CLI args with config file to produce [`ShowOptions`].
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

#[cfg(test)]
mod tests {
  use super::*;

  fn default_cli_args() -> CliArgs {
    CliArgs {
      date: None,
      country: "US".to_string(),
      types: vec![],
      networks: vec![],
      genres: vec![],
      languages: vec![],
      min_airtime: None,
      debug: false,
      no_color: false,
      json_log: false,
      slack: false,
    }
  }

  // --- Default values ---

  #[test]
  fn test_default_country() {
    let config = AppConfig::default();
    assert_eq!(config.country, "US");
  }

  #[test]
  fn test_default_min_airtime() {
    let config = AppConfig::default();
    assert_eq!(config.min_airtime, "18:00");
  }

  #[test]
  fn test_default_slack_is_none() {
    let config = AppConfig::default();
    assert!(config.slack.is_none());
  }

  // --- load_config ---

  #[test]
  fn test_load_config_missing_file_returns_default() {
    let config = load_config("/nonexistent/path/config.json").unwrap();
    assert_eq!(config.country, "US");
    assert_eq!(config.min_airtime, "18:00");
    assert!(config.types.is_empty());
  }

  #[test]
  fn test_load_config_valid_json() {
    let dir = std::env::temp_dir().join("whatsonrustytv_test_config");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("config.json");
    std::fs::write(
      &path,
      r#"{"country":"GB","types":["Scripted"],"networks":["BBC"]}"#,
    )
    .unwrap();
    let config = load_config(path.to_str().unwrap()).unwrap();
    assert_eq!(config.country, "GB");
    assert_eq!(config.types, vec!["Scripted"]);
    assert_eq!(config.networks, vec!["BBC"]);
    std::fs::remove_dir_all(&dir).ok();
  }

  #[test]
  fn test_load_config_invalid_json_returns_error() {
    let dir = std::env::temp_dir().join("whatsonrustytv_test_bad");
    std::fs::create_dir_all(&dir).unwrap();
    let path = dir.join("config.json");
    std::fs::write(&path, "not json").unwrap();
    assert!(load_config(path.to_str().unwrap()).is_err());
    std::fs::remove_dir_all(&dir).ok();
  }

  // --- merge_options ---

  #[test]
  fn test_merge_options_config_passthrough() {
    let config = AppConfig {
      country: "GB".to_string(),
      types: vec!["Reality".to_string()],
      networks: vec!["BBC".to_string()],
      languages: vec!["English".to_string()],
      ..AppConfig::default()
    };
    let args = CliArgs {
      date: Some("2026-01-01".to_string()),
      ..default_cli_args()
    };
    let opts = merge_options(&config, &args);
    assert_eq!(opts.date, "2026-01-01");
    assert_eq!(opts.country, "GB");
    assert_eq!(opts.types, vec!["Reality"]);
    assert_eq!(opts.networks, vec!["BBC"]);
  }

  #[test]
  fn test_merge_options_cli_overrides() {
    let config = AppConfig {
      types: vec!["Reality".to_string()],
      networks: vec!["BBC".to_string()],
      ..AppConfig::default()
    };
    let args = CliArgs {
      types: vec!["Scripted".to_string()],
      networks: vec!["HBO".to_string()],
      country: "CA".to_string(),
      ..default_cli_args()
    };
    let opts = merge_options(&config, &args);
    assert_eq!(opts.types, vec!["Scripted"]);
    assert_eq!(opts.networks, vec!["HBO"]);
    assert_eq!(opts.country, "CA");
  }

  #[test]
  fn test_merge_options_min_airtime_from_config() {
    let config = AppConfig {
      min_airtime: "20:00".to_string(),
      ..AppConfig::default()
    };
    let args = default_cli_args();
    let opts = merge_options(&config, &args);
    assert_eq!(opts.min_airtime, Some("20:00".to_string()));
  }

  #[test]
  fn test_merge_options_min_airtime_cli_override() {
    let config = AppConfig::default();
    let args = CliArgs {
      min_airtime: Some("22:00".to_string()),
      ..default_cli_args()
    };
    let opts = merge_options(&config, &args);
    assert_eq!(opts.min_airtime, Some("22:00".to_string()));
  }

  // --- resolve_slack_config ---

  #[test]
  fn test_resolve_slack_config_missing_returns_error() {
    let config = AppConfig::default();
    assert!(resolve_slack_config(&config).is_err());
  }

  #[test]
  fn test_resolve_slack_config_from_config() {
    let config = AppConfig {
      slack: Some(SlackConfig {
        token: "xoxb-test".to_string(),
        channel_id: "C123".to_string(),
        username: "TestBot".to_string(),
        icon_emoji: Some(":robot:".to_string()),
      }),
      ..AppConfig::default()
    };
    // Note: if SLACK_TOKEN/SLACK_CHANNEL env vars are set, they will override.
    // This test verifies the config values are used as the base.
    let slack = resolve_slack_config(&config).unwrap();
    assert_eq!(slack.username, "TestBot");
    assert_eq!(slack.icon_emoji, Some(":robot:".to_string()));
  }

  // --- JSON deserialization ---

  #[test]
  fn test_slack_config_camel_case_deserialization() {
    let json = r#"{"token":"t","channelId":"c"}"#;
    let config: SlackConfig = serde_json::from_str(json).unwrap();
    assert_eq!(config.token, "t");
    assert_eq!(config.channel_id, "c");
    assert_eq!(config.username, "WhatsOnTV"); // default
  }

  #[test]
  fn test_app_config_show_name_filter() {
    let json = r#"{"showNameFilter":["days of our lives"]}"#;
    let config: AppConfig = serde_json::from_str(json).unwrap();
    assert_eq!(config.show_name_filter, vec!["days of our lives"]);
  }

  #[test]
  fn test_merge_options_genre_passthrough() {
    let config = AppConfig {
      genres: vec!["Drama".to_string(), "Comedy".to_string()],
      ..AppConfig::default()
    };
    let args = default_cli_args();
    let opts = merge_options(&config, &args);
    assert_eq!(opts.genres, vec!["Drama", "Comedy"]);
  }

  #[test]
  fn test_merge_options_exclude_names_from_config() {
    let config = AppConfig {
      show_name_filter: vec!["Bad Show".to_string()],
      ..AppConfig::default()
    };
    let args = default_cli_args();
    let opts = merge_options(&config, &args);
    assert_eq!(opts.exclude_show_names, vec!["Bad Show"]);
  }

  // --- load_config_from_env ---

  #[test]
  fn test_load_config_from_env_valid_json() {
    temp_env::with_var(
      "APP_CONFIG",
      Some(r#"{"country":"GB","types":["Scripted"]}"#),
      || {
        let config = load_config_from_env();
        assert_eq!(config.country, "GB");
        assert_eq!(config.types, vec!["Scripted"]);
      },
    );
  }

  #[test]
  fn test_load_config_from_env_invalid_json() {
    temp_env::with_var("APP_CONFIG", Some("not json"), || {
      let config = load_config_from_env();
      assert_eq!(config.country, "US"); // default
    });
  }

  #[test]
  fn test_load_config_from_env_missing() {
    temp_env::with_var("APP_CONFIG", None::<&str>, || {
      let config = load_config_from_env();
      assert_eq!(config.country, "US");
      assert!(config.types.is_empty());
    });
  }

  // --- options_from_config ---

  #[test]
  fn test_options_from_config_with_date() {
    let config = AppConfig {
      country: "GB".to_string(),
      types: vec!["Scripted".to_string()],
      networks: vec!["BBC".to_string()],
      genres: vec!["Drama".to_string()],
      languages: vec!["English".to_string()],
      min_airtime: "20:00".to_string(),
      show_name_filter: vec!["Bad Show".to_string()],
      ..AppConfig::default()
    };
    let opts = options_from_config(&config, Some("2026-03-08"));
    assert_eq!(opts.date, "2026-03-08");
    assert_eq!(opts.country, "GB");
    assert_eq!(opts.types, vec!["Scripted"]);
    assert_eq!(opts.networks, vec!["BBC"]);
    assert_eq!(opts.genres, vec!["Drama"]);
    assert_eq!(opts.languages, vec!["English"]);
    assert_eq!(opts.min_airtime, Some("20:00".to_string()));
    assert_eq!(opts.exclude_show_names, vec!["Bad Show"]);
  }

  #[test]
  fn test_options_from_config_without_date() {
    let config = AppConfig::default();
    let opts = options_from_config(&config, None);
    // Should use today's date
    assert_eq!(opts.date.len(), 10);
    assert!(opts.date.contains('-'));
  }

  // --- resolve_slack_config_from_env ---

  #[test]
  fn test_resolve_slack_config_from_env_all_vars() {
    temp_env::with_vars(
      [
        ("SLACK_TOKEN", Some("xoxb-test-env")),
        ("SLACK_CHANNEL", Some("C456")),
        ("SLACK_USERNAME", Some("EnvBot")),
        ("SLACK_ICON_EMOJI", Some(":tv:")),
      ],
      || {
        let slack = resolve_slack_config_from_env().unwrap();
        assert_eq!(slack.token, "xoxb-test-env");
        assert_eq!(slack.channel_id, "C456");
        assert_eq!(slack.username, "EnvBot");
        assert_eq!(slack.icon_emoji, Some(":tv:".to_string()));
      },
    );
  }

  #[test]
  fn test_resolve_slack_config_from_env_missing_token() {
    temp_env::with_vars(
      [("SLACK_TOKEN", None), ("SLACK_CHANNEL", Some("C456"))],
      || {
        let result = resolve_slack_config_from_env();
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("SLACK_TOKEN"));
      },
    );
  }

  #[test]
  fn test_resolve_slack_config_from_env_missing_channel() {
    temp_env::with_vars(
      [("SLACK_TOKEN", Some("xoxb-test")), ("SLACK_CHANNEL", None)],
      || {
        let result = resolve_slack_config_from_env();
        assert!(result.is_err());
        assert!(result.unwrap_err().to_string().contains("SLACK_CHANNEL"));
      },
    );
  }

  #[test]
  fn test_resolve_slack_config_from_env_defaults() {
    temp_env::with_vars(
      [
        ("SLACK_TOKEN", Some("xoxb-test")),
        ("SLACK_CHANNEL", Some("C789")),
        ("SLACK_USERNAME", None),
        ("SLACK_ICON_EMOJI", None),
      ],
      || {
        let slack = resolve_slack_config_from_env().unwrap();
        assert_eq!(slack.username, "WhatsOnTV");
        assert!(slack.icon_emoji.is_none());
      },
    );
  }
}
