use std::collections::{HashMap, hash_map::Entry};

use regex::Regex;

use crate::models::options::ShowOptions;
use crate::models::show::Show;
use crate::utils::date::convert_time_to_minutes;
use crate::utils::network::strip_country_code;

/// Apply the full filtering pipeline to a list of shows.
/// Order matches the TypeScript implementation exactly.
pub fn apply_filters(shows: Vec<Show>, options: &ShowOptions) -> Vec<Show> {
  tracing::debug!(initial = shows.len(), "Starting filter pipeline");
  let shows = deduplicate(shows);
  tracing::debug!(remaining = shows.len(), "After deduplication");
  let shows = filter_valid_episodes(shows);
  tracing::debug!(remaining = shows.len(), "After valid episode filter");
  let shows = filter_by_type(shows, &options.types);
  tracing::debug!(remaining = shows.len(), "After type filter");
  let shows = filter_by_network(shows, &options.networks);
  tracing::debug!(remaining = shows.len(), "After network filter");
  let shows = filter_by_genre(shows, &options.genres);
  tracing::debug!(remaining = shows.len(), "After genre filter");
  let shows = filter_by_language(shows, &options.languages);
  tracing::debug!(remaining = shows.len(), "After language filter");
  let shows = filter_by_min_airtime(shows, options.min_airtime.as_deref());
  tracing::debug!(remaining = shows.len(), "After airtime filter");
  let shows = filter_by_name_exclusion(shows, &options.exclude_show_names);
  tracing::debug!(remaining = shows.len(), "After name exclusion filter");
  shows
}

/// Deduplicate shows by key "{id}-{season}-{number}". First occurrence wins.
fn deduplicate(shows: Vec<Show>) -> Vec<Show> {
  let mut seen = HashMap::new();
  let mut result = Vec::new();
  for show in shows {
    let key = format!("{}-{}-{}", show.id, show.season, show.number);
    if let Entry::Vacant(e) = seen.entry(key) {
      e.insert(true);
      result.push(show);
    }
  }
  result
}

/// Remove episodes with number <= 0 (specials, etc.).
fn filter_valid_episodes(shows: Vec<Show>) -> Vec<Show> {
  shows.into_iter().filter(|s| s.number > 0).collect()
}

/// Filter by show type (case-insensitive exact match).
fn filter_by_type(shows: Vec<Show>, types: &[String]) -> Vec<Show> {
  if types.is_empty() {
    return shows;
  }
  let lower_types: Vec<String> = types.iter().map(|t| t.to_lowercase()).collect();
  shows
    .into_iter()
    .filter(|s| lower_types.contains(&s.show_type.to_lowercase()))
    .collect()
}

/// Filter by network (case-insensitive exact match after stripping country codes).
fn filter_by_network(shows: Vec<Show>, networks: &[String]) -> Vec<Show> {
  if networks.is_empty() {
    return shows;
  }
  let lower_networks: Vec<String> = networks.iter().map(|n| n.to_lowercase()).collect();
  shows
    .into_iter()
    .filter(|s| {
      let show_network = strip_country_code(&s.network).to_lowercase();
      lower_networks.contains(&show_network)
    })
    .collect()
}

/// Filter by genre (any genre in the show matches any genre in the filter, case-insensitive).
fn filter_by_genre(shows: Vec<Show>, genres: &[String]) -> Vec<Show> {
  if genres.is_empty() {
    return shows;
  }
  let lower_genres: Vec<String> = genres.iter().map(|g| g.to_lowercase()).collect();
  shows
    .into_iter()
    .filter(|s| {
      s.genres
        .iter()
        .any(|sg| lower_genres.contains(&sg.to_lowercase()))
    })
    .collect()
}

/// Filter by language (case-insensitive exact match). Shows with None language are excluded.
fn filter_by_language(shows: Vec<Show>, languages: &[String]) -> Vec<Show> {
  if languages.is_empty() {
    return shows;
  }
  let lower_langs: Vec<String> = languages.iter().map(|l| l.to_lowercase()).collect();
  shows
    .into_iter()
    .filter(|s| match &s.language {
      Some(lang) => lower_langs.contains(&lang.to_lowercase()),
      None => false,
    })
    .collect()
}

/// Filter by minimum airtime. Shows with no airtime (streaming) always pass.
fn filter_by_min_airtime(shows: Vec<Show>, min_airtime: Option<&str>) -> Vec<Show> {
  let min_airtime = match min_airtime {
    Some(t) if !t.is_empty() => t,
    _ => return shows,
  };

  let min_minutes = convert_time_to_minutes(min_airtime);
  if min_minutes < 0 {
    return shows;
  }

  shows
    .into_iter()
    .filter(|s| match &s.airtime {
      Some(at) if !at.trim().is_empty() => convert_time_to_minutes(at) >= min_minutes,
      _ => true, // No airtime (streaming) always passes
    })
    .collect()
}

/// Filter out shows whose names match exclusion patterns (regex or literal, case-insensitive).
fn filter_by_name_exclusion(shows: Vec<Show>, patterns: &[String]) -> Vec<Show> {
  if patterns.is_empty() {
    return shows;
  }

  let compiled: Vec<Regex> = patterns
    .iter()
    .map(|p| {
      // Try as regex first; fallback to escaped literal
      Regex::new(&format!("(?i){p}"))
        .unwrap_or_else(|_| Regex::new(&format!("(?i){}", regex::escape(p))).unwrap())
    })
    .collect();

  shows
    .into_iter()
    .filter(|s| !compiled.iter().any(|re| re.is_match(&s.name)))
    .collect()
}

#[cfg(test)]
mod tests {
  use super::*;

  fn make_show(id: i64, name: &str, show_type: &str, network: &str) -> Show {
    Show {
      id,
      name: name.to_string(),
      show_type: show_type.to_string(),
      language: Some("English".to_string()),
      genres: vec!["Drama".to_string()],
      network: network.to_string(),
      summary: None,
      airtime: Some("21:00".to_string()),
      season: 1,
      number: 1,
    }
  }

  #[test]
  fn test_deduplicate() {
    let shows = vec![
      make_show(1, "Show A", "Scripted", "HBO (US)"),
      make_show(1, "Show A", "Scripted", "HBO (US)"), // duplicate
      make_show(2, "Show B", "Reality", "CBS (US)"),
    ];
    let result = deduplicate(shows);
    assert_eq!(result.len(), 2);
  }

  #[test]
  fn test_filter_valid_episodes() {
    let mut show = make_show(1, "Show A", "Scripted", "HBO");
    show.number = 0;
    let shows = vec![show, make_show(2, "Show B", "Scripted", "HBO")];
    let result = filter_valid_episodes(shows);
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].name, "Show B");
  }

  #[test]
  fn test_filter_by_type() {
    let shows = vec![
      make_show(1, "Show A", "Scripted", "HBO"),
      make_show(2, "Show B", "Reality", "CBS"),
      make_show(3, "Show C", "News", "NBC"),
    ];
    let result = filter_by_type(shows, &["Scripted".to_string(), "Reality".to_string()]);
    assert_eq!(result.len(), 2);
  }

  #[test]
  fn test_filter_by_network_strips_country() {
    let shows = vec![
      make_show(1, "Show A", "Scripted", "HBO (US)"),
      make_show(2, "Show B", "Reality", "CBS (US)"),
      make_show(3, "Show C", "Scripted", "BBC One"),
    ];
    let result = filter_by_network(shows, &["HBO".to_string()]);
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].name, "Show A");
  }

  #[test]
  fn test_filter_by_min_airtime_streaming_passes() {
    let mut streaming = make_show(1, "Stream Show", "Scripted", "Netflix");
    streaming.airtime = None;
    let mut early = make_show(2, "Early Show", "Scripted", "NBC");
    early.airtime = Some("10:00".to_string());
    let late = make_show(3, "Late Show", "Scripted", "HBO");

    let shows = vec![streaming, early, late];
    let result = filter_by_min_airtime(shows, Some("18:00"));
    assert_eq!(result.len(), 2);
    assert_eq!(result[0].name, "Stream Show");
    assert_eq!(result[1].name, "Late Show");
  }

  #[test]
  fn test_filter_by_name_exclusion() {
    let shows = vec![
      make_show(1, "Days of Our Lives", "Scripted", "NBC"),
      make_show(2, "Good Show", "Scripted", "HBO"),
    ];
    let result = filter_by_name_exclusion(shows, &["days of our lives".to_string()]);
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].name, "Good Show");
  }

  #[test]
  fn test_filter_by_genre_any_match() {
    let mut show = make_show(1, "Show A", "Scripted", "HBO");
    show.genres = vec!["Drama".to_string(), "Thriller".to_string()];
    let shows = vec![show];
    let result = filter_by_genre(shows, &["Thriller".to_string()]);
    assert_eq!(result.len(), 1);
  }

  #[test]
  fn test_filter_by_language_none_excluded() {
    let mut show = make_show(1, "Foreign Show", "Scripted", "HBO");
    show.language = None;
    let shows = vec![show];
    let result = filter_by_language(shows, &["English".to_string()]);
    assert!(result.is_empty());
  }

  #[test]
  fn test_filter_by_type_case_insensitive() {
    let shows = vec![make_show(1, "Show A", "Scripted", "HBO")];
    let result = filter_by_type(shows, &["scripted".to_string()]);
    assert_eq!(result.len(), 1);
  }

  #[test]
  fn test_name_exclusion_regex_pattern() {
    let shows = vec![
      make_show(1, "The Bachelor", "Reality", "ABC"),
      make_show(2, "Industry", "Scripted", "HBO"),
    ];
    let result = filter_by_name_exclusion(shows, &["^The .*".to_string()]);
    assert_eq!(result.len(), 1);
    assert_eq!(result[0].name, "Industry");
  }
}
