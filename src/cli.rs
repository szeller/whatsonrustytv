use clap::Parser;

/// Validate that a date string is in YYYY-MM-DD format and represents a real calendar date.
fn parse_date(s: &str) -> Result<String, String> {
  chrono::NaiveDate::parse_from_str(s, "%Y-%m-%d")
    .map(|_| s.to_string())
    .map_err(|_| format!("invalid date '{s}': expected YYYY-MM-DD format (e.g. 2026-03-07)"))
}

/// TV schedule viewer — shows what's on TV today.
#[derive(Parser, Debug)]
#[command(name = "whatsontv", version, about)]
#[allow(clippy::struct_excessive_bools)]
pub struct CliArgs {
  /// Date in YYYY-MM-DD format (default: today)
  #[arg(short = 'd', long, value_parser = parse_date)]
  pub date: Option<String>,

  /// Country code (e.g., US, GB, CA)
  #[arg(short = 'c', long, default_value = "US")]
  pub country: String,

  /// Show types to include (comma-separated, e.g., Scripted,Reality)
  #[arg(short = 't', long, value_delimiter = ',')]
  pub types: Vec<String>,

  /// Networks to include (comma-separated, e.g., HBO,Netflix)
  #[arg(short = 'n', long, value_delimiter = ',')]
  pub networks: Vec<String>,

  /// Genres to include (comma-separated, e.g., Drama,Comedy)
  #[arg(short = 'g', long, value_delimiter = ',')]
  pub genres: Vec<String>,

  /// Languages to include (comma-separated, e.g., English,Spanish)
  #[arg(short = 'l', long, value_delimiter = ',')]
  pub languages: Vec<String>,

  /// Minimum airtime in HH:MM 24-hour format (e.g., 18:00)
  #[arg(long)]
  pub min_airtime: Option<String>,

  /// Enable debug logging
  #[arg(short = 'D', long)]
  pub debug: bool,

  /// Disable colored output
  #[arg(long)]
  pub no_color: bool,

  /// Output logs as JSON (for Lambda/CloudWatch)
  #[arg(long)]
  pub json_log: bool,

  /// Send output to Slack instead of console
  #[arg(long)]
  pub slack: bool,
}

#[cfg(test)]
mod tests {
  use super::*;

  fn parse(args: &[&str]) -> CliArgs {
    CliArgs::parse_from(args)
  }

  #[test]
  fn test_default_values() {
    let args = parse(&["whatsontv"]);
    assert_eq!(args.country, "US");
    assert!(args.date.is_none());
    assert!(!args.debug);
    assert!(!args.no_color);
    assert!(!args.json_log);
    assert!(!args.slack);
    assert!(args.types.is_empty());
    assert!(args.networks.is_empty());
  }

  #[test]
  fn test_date_short_flag() {
    let args = parse(&["whatsontv", "-d", "2026-02-22"]);
    assert_eq!(args.date, Some("2026-02-22".to_string()));
  }

  #[test]
  fn test_date_long_flag() {
    let args = parse(&["whatsontv", "--date", "2026-02-22"]);
    assert_eq!(args.date, Some("2026-02-22".to_string()));
  }

  #[test]
  fn test_country_short_flag() {
    let args = parse(&["whatsontv", "-c", "GB"]);
    assert_eq!(args.country, "GB");
  }

  #[test]
  fn test_debug_short_flag() {
    let args = parse(&["whatsontv", "-D"]);
    assert!(args.debug);
  }

  #[test]
  fn test_comma_separated_types() {
    let args = parse(&["whatsontv", "-t", "Scripted,Reality"]);
    assert_eq!(args.types, vec!["Scripted", "Reality"]);
  }

  #[test]
  fn test_comma_separated_networks() {
    let args = parse(&["whatsontv", "-n", "HBO,Netflix,CBS"]);
    assert_eq!(args.networks, vec!["HBO", "Netflix", "CBS"]);
  }

  #[test]
  fn test_comma_separated_genres() {
    let args = parse(&["whatsontv", "-g", "Drama,Comedy"]);
    assert_eq!(args.genres, vec!["Drama", "Comedy"]);
  }

  #[test]
  fn test_comma_separated_languages() {
    let args = parse(&["whatsontv", "-l", "English,Spanish"]);
    assert_eq!(args.languages, vec!["English", "Spanish"]);
  }

  #[test]
  fn test_slack_flag() {
    let args = parse(&["whatsontv", "--slack"]);
    assert!(args.slack);
  }

  #[test]
  fn test_no_color_flag() {
    let args = parse(&["whatsontv", "--no-color"]);
    assert!(args.no_color);
  }

  #[test]
  fn test_min_airtime() {
    let args = parse(&["whatsontv", "--min-airtime", "20:00"]);
    assert_eq!(args.min_airtime, Some("20:00".to_string()));
  }

  #[test]
  fn test_parse_date_valid() {
    assert_eq!(parse_date("2026-03-07"), Ok("2026-03-07".to_string()));
  }

  #[test]
  fn test_parse_date_invalid_format() {
    assert!(parse_date("03-07-2026").is_err());
  }

  #[test]
  fn test_parse_date_invalid_calendar_date() {
    assert!(parse_date("2026-02-30").is_err());
  }

  #[test]
  fn test_parse_date_wrong_separator() {
    assert!(parse_date("2026/03/07").is_err());
  }

  #[test]
  fn test_parse_date_not_a_date() {
    assert!(parse_date("bad-date").is_err());
  }

  #[test]
  fn test_json_log_flag() {
    let args = parse(&["whatsontv", "--json-log"]);
    assert!(args.json_log);
  }

  #[test]
  fn test_multiple_flags_combined() {
    let args = parse(&[
      "whatsontv",
      "-d",
      "2026-01-01",
      "-c",
      "GB",
      "-t",
      "Scripted",
      "-D",
      "--slack",
    ]);
    assert_eq!(args.date, Some("2026-01-01".to_string()));
    assert_eq!(args.country, "GB");
    assert_eq!(args.types, vec!["Scripted"]);
    assert!(args.debug);
    assert!(args.slack);
  }
}
