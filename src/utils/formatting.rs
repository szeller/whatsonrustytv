use std::collections::HashSet;

use crate::models::show::Show;
use crate::utils::episode::format_episode_ranges;
use crate::utils::network::{all_no_airtime, group_by_show_id, sort_shows_by_time};

/// Represents how multiple episodes of the same show should be displayed.
pub enum ConsolidatedShow {
  /// A single episode.
  Single(Show),
  /// Multiple episodes without airtime, consolidated into an episode range string.
  EpisodeRange { show: Show, range: String },
  /// Multiple episodes with different airtimes, shown on separate lines.
  MultiEpisode(Vec<Show>),
}

/// Consolidate shows by grouping same-ID episodes and deciding display strategy.
///
/// Sorts by time, groups by show ID, then for each group:
/// - 1 episode → `Single`
/// - Multiple episodes, all without airtime → `EpisodeRange`
/// - Multiple episodes with airtimes → `MultiEpisode`
pub fn consolidate_shows(shows: &[Show]) -> Vec<ConsolidatedShow> {
  let mut sorted = shows.to_vec();
  sort_shows_by_time(&mut sorted);

  let show_groups = group_by_show_id(&sorted);
  let mut processed_ids = HashSet::new();
  let mut result = Vec::new();

  for show in &sorted {
    let show_id = show.id.to_string();
    if processed_ids.contains(&show_id) {
      continue;
    }
    processed_ids.insert(show_id.clone());

    let Some(group) = show_groups.get(&show_id) else {
      continue;
    };

    if group.len() == 1 {
      result.push(ConsolidatedShow::Single(show.clone()));
    } else if all_no_airtime(group) {
      let mut eps = group.clone();
      eps.sort_by(|a, b| a.season.cmp(&b.season).then(a.number.cmp(&b.number)));
      let range = format_episode_ranges(&eps);
      result.push(ConsolidatedShow::EpisodeRange {
        show: eps[0].clone(),
        range,
      });
    } else {
      let mut eps = group.clone();
      sort_shows_by_time(&mut eps);
      result.push(ConsolidatedShow::MultiEpisode(eps));
    }
  }

  result
}

#[cfg(test)]
mod tests {
  use super::*;

  fn make_show(id: i64, name: &str, airtime: Option<&str>, season: i32, number: i32) -> Show {
    Show {
      id,
      name: name.to_string(),
      show_type: "Scripted".to_string(),
      language: Some("English".to_string()),
      genres: vec![],
      network: "HBO (US)".to_string(),
      summary: None,
      airtime: airtime.map(ToString::to_string),
      season,
      number,
    }
  }

  #[test]
  fn test_single_episode() {
    let shows = vec![make_show(1, "Industry", Some("21:00"), 4, 7)];
    let result = consolidate_shows(&shows);
    assert_eq!(result.len(), 1);
    assert!(matches!(&result[0], ConsolidatedShow::Single(s) if s.name == "Industry"));
  }

  #[test]
  fn test_episode_range_no_airtime() {
    let shows = vec![
      make_show(1, "Binge Show", None, 1, 1),
      make_show(1, "Binge Show", None, 1, 2),
      make_show(1, "Binge Show", None, 1, 3),
    ];
    let result = consolidate_shows(&shows);
    assert_eq!(result.len(), 1);
    match &result[0] {
      ConsolidatedShow::EpisodeRange { show, range } => {
        assert_eq!(show.name, "Binge Show");
        assert_eq!(range, "S01E01-03");
      }
      _ => panic!("Expected EpisodeRange"),
    }
  }

  #[test]
  fn test_multi_episode_with_airtime() {
    let shows = vec![
      make_show(1, "Show", Some("21:00"), 1, 1),
      make_show(1, "Show", Some("22:00"), 1, 2),
    ];
    let result = consolidate_shows(&shows);
    assert_eq!(result.len(), 1);
    match &result[0] {
      ConsolidatedShow::MultiEpisode(eps) => {
        assert_eq!(eps.len(), 2);
      }
      _ => panic!("Expected MultiEpisode"),
    }
  }

  #[test]
  fn test_mixed_show_ids() {
    let shows = vec![
      make_show(1, "Show A", Some("21:00"), 1, 1),
      make_show(2, "Show B", None, 1, 1),
      make_show(2, "Show B", None, 1, 2),
    ];
    let result = consolidate_shows(&shows);
    assert_eq!(result.len(), 2);
    assert!(matches!(&result[0], ConsolidatedShow::Single(s) if s.name == "Show A"));
    assert!(
      matches!(&result[1], ConsolidatedShow::EpisodeRange { show, .. } if show.name == "Show B")
    );
  }

  #[test]
  fn test_preserves_sort_order() {
    let shows = vec![
      make_show(2, "Later Show", Some("22:00"), 1, 1),
      make_show(1, "Earlier Show", Some("20:00"), 1, 1),
    ];
    let result = consolidate_shows(&shows);
    assert_eq!(result.len(), 2);
    assert!(matches!(&result[0], ConsolidatedShow::Single(s) if s.name == "Earlier Show"));
    assert!(matches!(&result[1], ConsolidatedShow::Single(s) if s.name == "Later Show"));
  }
}
