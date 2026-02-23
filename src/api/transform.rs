use crate::api::tvmaze::{ScheduleItem, TvMazeNetwork, TvMazeShowDetails};
use crate::models::show::Show;

/// Extract a numeric value from a `serde_json::Value` (handles both Number and String).
fn value_to_i32(val: &serde_json::Value) -> i32 {
  match val {
    serde_json::Value::Number(n) => i32::try_from(n.as_i64().unwrap_or(0)).unwrap_or(0),
    serde_json::Value::String(s) => s.parse::<i32>().unwrap_or(0),
    _ => 0,
  }
}

/// Format a network name with optional country code.
/// e.g., "HBO" + country "US" -> "HBO (US)", "Netflix" + no country -> "Netflix"
fn format_network_name(
  network: Option<&TvMazeNetwork>,
  web_channel: Option<&TvMazeNetwork>,
) -> String {
  if let Some(net) = network {
    if let Some(ref country) = net.country {
      return format!("{} ({})", net.name, country.code);
    }
    return net.name.clone();
  }

  if let Some(wc) = web_channel {
    if let Some(ref country) = wc.country {
      return format!("{} ({})", wc.name, country.code);
    }
    return wc.name.clone();
  }

  "Unknown Network".to_string()
}

/// Transform a raw `TVMaze` schedule item into a domain Show.
pub fn transform_schedule_item(item: &ScheduleItem) -> Option<Show> {
  // Determine the show details: web items use _embedded.show, network items use .show
  let show_details: &TvMazeShowDetails = if let Some(ref embedded) = item.embedded {
    &embedded.show
  } else {
    item.show.as_ref()?
  };

  let id = show_details.id.unwrap_or(0);
  let name = show_details
    .name
    .as_deref()
    .filter(|s| !s.is_empty())
    .unwrap_or("Unknown Show")
    .to_string();
  let show_type = show_details
    .show_type
    .as_deref()
    .filter(|s| !s.is_empty())
    .unwrap_or("unknown")
    .to_string();
  let language = show_details
    .language
    .as_deref()
    .filter(|s| !s.is_empty())
    .map(ToString::to_string);
  let genres = show_details.genres.clone().unwrap_or_default();
  let summary = show_details
    .summary
    .as_deref()
    .filter(|s| !s.is_empty())
    .map(ToString::to_string);

  let network = format_network_name(
    show_details.network.as_ref(),
    show_details.web_channel.as_ref(),
  );

  let airtime = item
    .airtime
    .as_deref()
    .filter(|s| !s.is_empty())
    .map(ToString::to_string);

  let season = item.season.as_ref().map_or(0, value_to_i32);
  let number = item.number.as_ref().map_or(0, value_to_i32);

  Some(Show {
    id,
    name,
    show_type,
    language,
    genres,
    network,
    summary,
    airtime,
    season,
    number,
  })
}

/// Transform a list of raw schedule items into domain Shows.
/// Logs a warning for each item that fails to transform.
pub fn transform_schedule(items: &[ScheduleItem]) -> Vec<Show> {
  let mut shows = Vec::new();
  let mut skipped = 0;

  for item in items {
    if let Some(show) = transform_schedule_item(item) {
      shows.push(show);
    } else {
      skipped += 1;
      let show_name = item
        .show
        .as_ref()
        .or_else(|| item.embedded.as_ref().map(|e| &e.show))
        .and_then(|s| s.name.as_deref())
        .unwrap_or("unknown");
      tracing::warn!(show_name, "Skipped schedule item: failed to transform");
    }
  }

  if skipped > 0 {
    tracing::debug!(skipped, total = items.len(), "Transform summary");
  }

  shows
}

#[cfg(test)]
mod tests {
  use super::*;
  use crate::api::tvmaze::{EmbeddedShow, TvMazeCountry};

  fn make_network(name: &str, country_code: Option<&str>) -> TvMazeNetwork {
    TvMazeNetwork {
      name: name.to_string(),
      country: country_code.map(|c| TvMazeCountry {
        code: c.to_string(),
      }),
    }
  }

  fn make_show_details(id: i64, name: &str) -> TvMazeShowDetails {
    TvMazeShowDetails {
      id: Some(id),
      name: Some(name.to_string()),
      show_type: Some("Scripted".to_string()),
      language: Some("English".to_string()),
      genres: Some(vec!["Drama".to_string()]),
      network: Some(make_network("HBO", Some("US"))),
      web_channel: None,
      summary: Some("A test show.".to_string()),
    }
  }

  fn make_schedule_item(id: i64, show_details: TvMazeShowDetails) -> ScheduleItem {
    ScheduleItem {
      id,
      airtime: Some("21:00".to_string()),
      season: Some(serde_json::Value::Number(1.into())),
      number: Some(serde_json::Value::Number(1.into())),
      show: Some(show_details),
      embedded: None,
    }
  }

  // --- value_to_i32 tests ---

  #[test]
  fn test_value_to_i32_number() {
    let val = serde_json::Value::Number(42.into());
    assert_eq!(value_to_i32(&val), 42);
  }

  #[test]
  fn test_value_to_i32_string() {
    let val = serde_json::Value::String("7".to_string());
    assert_eq!(value_to_i32(&val), 7);
  }

  #[test]
  fn test_value_to_i32_null() {
    assert_eq!(value_to_i32(&serde_json::Value::Null), 0);
  }

  #[test]
  fn test_value_to_i32_invalid_string() {
    let val = serde_json::Value::String("abc".to_string());
    assert_eq!(value_to_i32(&val), 0);
  }

  // --- format_network_name tests ---

  #[test]
  fn test_format_network_name_with_country() {
    let net = make_network("HBO", Some("US"));
    assert_eq!(format_network_name(Some(&net), None), "HBO (US)");
  }

  #[test]
  fn test_format_network_name_without_country() {
    let net = make_network("HBO", None);
    assert_eq!(format_network_name(Some(&net), None), "HBO");
  }

  #[test]
  fn test_format_network_name_web_channel_fallback() {
    let wc = make_network("Netflix", None);
    assert_eq!(format_network_name(None, Some(&wc)), "Netflix");
  }

  #[test]
  fn test_format_network_name_web_channel_with_country() {
    let wc = make_network("Crave", Some("CA"));
    assert_eq!(format_network_name(None, Some(&wc)), "Crave (CA)");
  }

  #[test]
  fn test_format_network_name_neither() {
    assert_eq!(format_network_name(None, None), "Unknown Network");
  }

  #[test]
  fn test_format_network_name_network_wins_over_web_channel() {
    let net = make_network("HBO", Some("US"));
    let wc = make_network("Netflix", None);
    assert_eq!(format_network_name(Some(&net), Some(&wc)), "HBO (US)");
  }

  // --- transform_schedule_item tests ---

  #[test]
  fn test_transform_network_show() {
    let details = make_show_details(44778, "Industry");
    let item = make_schedule_item(1, details);
    let show = transform_schedule_item(&item).unwrap();
    assert_eq!(show.id, 44778);
    assert_eq!(show.name, "Industry");
    assert_eq!(show.network, "HBO (US)");
    assert_eq!(show.airtime, Some("21:00".to_string()));
    assert_eq!(show.season, 1);
    assert_eq!(show.number, 1);
  }

  #[test]
  fn test_transform_web_show() {
    let details = TvMazeShowDetails {
      network: None,
      web_channel: Some(make_network("Netflix", None)),
      ..make_show_details(55001, "Stream Show")
    };
    let item = ScheduleItem {
      id: 2,
      airtime: Some(String::new()),
      season: Some(serde_json::Value::Number(1.into())),
      number: Some(serde_json::Value::Number(1.into())),
      show: None,
      embedded: Some(EmbeddedShow { show: details }),
    };
    let show = transform_schedule_item(&item).unwrap();
    assert_eq!(show.name, "Stream Show");
    assert_eq!(show.network, "Netflix");
    assert_eq!(show.airtime, None); // empty string filtered to None
  }

  #[test]
  fn test_transform_missing_show_returns_none() {
    let item = ScheduleItem {
      id: 3,
      airtime: None,
      season: None,
      number: None,
      show: None,
      embedded: None,
    };
    assert!(transform_schedule_item(&item).is_none());
  }

  #[test]
  fn test_transform_missing_name_defaults() {
    let details = TvMazeShowDetails {
      name: None,
      ..make_show_details(1, "")
    };
    let item = make_schedule_item(1, details);
    let show = transform_schedule_item(&item).unwrap();
    assert_eq!(show.name, "Unknown Show");
  }

  #[test]
  fn test_transform_empty_name_defaults() {
    let details = TvMazeShowDetails {
      name: Some(String::new()),
      ..make_show_details(1, "")
    };
    let item = make_schedule_item(1, details);
    let show = transform_schedule_item(&item).unwrap();
    assert_eq!(show.name, "Unknown Show");
  }

  #[test]
  fn test_transform_missing_type_defaults() {
    let details = TvMazeShowDetails {
      show_type: None,
      ..make_show_details(1, "Test")
    };
    let item = make_schedule_item(1, details);
    let show = transform_schedule_item(&item).unwrap();
    assert_eq!(show.show_type, "unknown");
  }

  #[test]
  fn test_transform_season_number_as_strings() {
    let details = make_show_details(1, "Test");
    let item = ScheduleItem {
      id: 1,
      airtime: Some("20:00".to_string()),
      season: Some(serde_json::Value::String("4".to_string())),
      number: Some(serde_json::Value::String("7".to_string())),
      show: Some(details),
      embedded: None,
    };
    let show = transform_schedule_item(&item).unwrap();
    assert_eq!(show.season, 4);
    assert_eq!(show.number, 7);
  }

  // --- transform_schedule tests ---

  #[test]
  fn test_transform_schedule_filters_failures() {
    let items = vec![
      make_schedule_item(1, make_show_details(100, "Good Show")),
      ScheduleItem {
        id: 2,
        airtime: None,
        season: None,
        number: None,
        show: None,
        embedded: None,
      },
      make_schedule_item(3, make_show_details(200, "Another Good Show")),
    ];
    let shows = transform_schedule(&items);
    assert_eq!(shows.len(), 2);
    assert_eq!(shows[0].name, "Good Show");
    assert_eq!(shows[1].name, "Another Good Show");
  }

  #[test]
  fn test_transform_schedule_empty_input() {
    let shows = transform_schedule(&[]);
    assert!(shows.is_empty());
  }
}
