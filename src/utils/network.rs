use regex::Regex;
use std::collections::BTreeMap;
use std::sync::LazyLock;

use crate::models::show::{NetworkGroups, Show};
use crate::utils::date::convert_time_to_minutes;

/// Compiled regex for stripping country code suffixes like " (US)".
static COUNTRY_CODE_RE: LazyLock<Regex> = LazyLock::new(|| Regex::new(r" \([A-Z]{2}\)$").unwrap());

/// Strip country code suffix like " (US)" from a network name for grouping.
pub fn strip_country_code(network: &str) -> String {
  COUNTRY_CODE_RE.replace(network, "").to_string()
}

/// Group shows by their network name (country codes stripped).
pub fn group_by_network(shows: &[Show]) -> NetworkGroups {
  let mut groups: BTreeMap<String, Vec<Show>> = BTreeMap::new();
  for show in shows {
    let network_name = strip_country_code(&show.network);
    groups
      .entry(if network_name.is_empty() {
        "Unknown Network".to_string()
      } else {
        network_name
      })
      .or_default()
      .push(show.clone());
  }
  groups
}

/// Compare two shows by season then episode number.
fn compare_episodes(a: &Show, b: &Show) -> std::cmp::Ordering {
  a.season.cmp(&b.season).then(a.number.cmp(&b.number))
}

/// Sort shows by airtime, then by name, then by episode.
/// Matches the TS sortShowsByTime logic.
pub fn sort_shows_by_time(shows: &mut [Show]) {
  shows.sort_by(|a, b| {
    let a_time = a.airtime.as_deref().filter(|s| !s.is_empty());
    let b_time = b.airtime.as_deref().filter(|s| !s.is_empty());

    match (a_time, b_time) {
      (Some(at), Some(bt)) => {
        let a_min = convert_time_to_minutes(at);
        let b_min = convert_time_to_minutes(bt);
        if a_min != b_min {
          return a_min.cmp(&b_min);
        }
        if a.name != b.name {
          return a.name.cmp(&b.name);
        }
        compare_episodes(a, b)
      }
      (Some(_), None) => std::cmp::Ordering::Less,
      (None, Some(_)) => std::cmp::Ordering::Greater,
      (None, None) => {
        if a.name == b.name {
          compare_episodes(a, b)
        } else {
          a.name.cmp(&b.name)
        }
      }
    }
  });
}

/// Group shows within a network by show ID.
pub fn group_by_show_id(shows: &[Show]) -> BTreeMap<String, Vec<Show>> {
  let mut groups: BTreeMap<String, Vec<Show>> = BTreeMap::new();
  for show in shows {
    groups
      .entry(show.id.to_string())
      .or_default()
      .push(show.clone());
  }
  groups
}

/// Check if all shows have no airtime.
pub fn all_no_airtime(shows: &[Show]) -> bool {
  shows
    .iter()
    .all(|s| s.airtime.as_deref().is_none_or(str::is_empty))
}

#[cfg(test)]
mod tests {
  use super::*;

  fn make_show(name: &str, network: &str, airtime: Option<&str>) -> Show {
    Show {
      id: 1,
      name: name.to_string(),
      show_type: "Scripted".to_string(),
      language: None,
      genres: vec![],
      network: network.to_string(),
      summary: None,
      airtime: airtime.map(ToString::to_string),
      season: 1,
      number: 1,
    }
  }

  #[test]
  fn test_strip_country_code() {
    assert_eq!(strip_country_code("HBO (US)"), "HBO");
    assert_eq!(strip_country_code("Netflix"), "Netflix");
    assert_eq!(strip_country_code("BBC One (GB)"), "BBC One");
  }

  #[test]
  fn test_group_by_network() {
    let shows = vec![
      make_show("A", "HBO (US)", Some("21:00")),
      make_show("B", "HBO (US)", Some("22:00")),
      make_show("C", "Netflix", None),
    ];
    let groups = group_by_network(&shows);
    assert_eq!(groups.len(), 2);
    assert_eq!(groups["HBO"].len(), 2);
    assert_eq!(groups["Netflix"].len(), 1);
  }

  #[test]
  fn test_sort_shows_by_time() {
    let mut shows = vec![
      make_show("Later", "HBO", Some("22:00")),
      make_show("Earlier", "HBO", Some("20:00")),
      make_show("Streaming", "Netflix", None),
    ];
    sort_shows_by_time(&mut shows);
    assert_eq!(shows[0].name, "Earlier");
    assert_eq!(shows[1].name, "Later");
    assert_eq!(shows[2].name, "Streaming");
  }

  #[test]
  fn test_group_by_show_id() {
    let mut show_a = make_show("Show A", "HBO", Some("21:00"));
    show_a.id = 100;
    let mut show_a2 = make_show("Show A", "HBO", Some("22:00"));
    show_a2.id = 100;
    let mut show_b = make_show("Show B", "NBC", Some("20:00"));
    show_b.id = 200;

    let groups = group_by_show_id(&[show_a, show_a2, show_b]);
    assert_eq!(groups.len(), 2);
    assert_eq!(groups["100"].len(), 2);
    assert_eq!(groups["200"].len(), 1);
  }

  #[test]
  fn test_all_no_airtime_true() {
    let shows = vec![
      make_show("A", "Netflix", None),
      make_show("B", "Netflix", None),
    ];
    assert!(all_no_airtime(&shows));
  }

  #[test]
  fn test_all_no_airtime_false() {
    let shows = vec![
      make_show("A", "HBO", Some("21:00")),
      make_show("B", "Netflix", None),
    ];
    assert!(!all_no_airtime(&shows));
  }

  #[test]
  fn test_all_no_airtime_empty_string() {
    let shows = vec![make_show("A", "Netflix", Some(""))];
    assert!(all_no_airtime(&shows));
  }

  #[test]
  fn test_group_by_network_empty_network() {
    let show = make_show("A", "", None);
    let groups = group_by_network(&[show]);
    assert!(groups.contains_key("Unknown Network"));
  }
}
