use std::collections::HashSet;

use crate::models::show::{NetworkGroups, Show};
use crate::slack::types::{SlackBlock, SlackTextObject};
use crate::utils::date::format_time_with_period;
use crate::utils::episode::{format_episode_info, format_episode_ranges};
use crate::utils::network::{all_no_airtime, group_by_show_id, sort_shows_by_time};

/// Format a single show as a Slack bullet point.
fn format_show_bullet(show: &Show) -> String {
  let episode = format_episode_info(show.season, show.number);
  let has_airtime = show.airtime.as_deref().is_some_and(|a| !a.is_empty());

  if has_airtime {
    let time = format_time_with_period(show.airtime.as_deref().unwrap_or(""));
    format!("\u{2022} {} {episode} ({time})", show.name)
  } else {
    format!("\u{2022} {} {episode}", show.name)
  }
}

/// Format multiple episodes (no airtime) as a single bullet with episode range.
fn format_episode_range_bullet(shows: &[Show]) -> String {
  let mut sorted = shows.to_vec();
  sorted.sort_by(|a, b| a.season.cmp(&b.season).then(a.number.cmp(&b.number)));
  let range = format_episode_ranges(&sorted);
  let name = &sorted[0].name;
  format!("\u{2022} {name} {range}")
}

/// Format all shows within a single network as bullet lines.
fn format_network_bullets(shows: &[Show]) -> String {
  let mut sorted = shows.to_vec();
  sort_shows_by_time(&mut sorted);

  let show_groups = group_by_show_id(&sorted);
  let mut processed_ids = HashSet::new();
  let mut bullets = Vec::new();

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
      bullets.push(format_show_bullet(show));
    } else if all_no_airtime(group) {
      bullets.push(format_episode_range_bullet(group));
    } else {
      let mut eps = group.clone();
      sort_shows_by_time(&mut eps);
      for ep in &eps {
        bullets.push(format_show_bullet(ep));
      }
    }
  }

  bullets.join("\n")
}

/// Format `NetworkGroups` into Slack Block Kit blocks.
pub fn format_slack_blocks(network_groups: &NetworkGroups, date: &str) -> Vec<SlackBlock> {
  let mut blocks = Vec::new();

  // Header block
  blocks.push(SlackBlock::Header {
    text: SlackTextObject {
      text_type: "plain_text".to_string(),
      text: format!("TV Shows for {date}"),
      emoji: Some(true),
    },
  });

  // Network context blocks
  for (network, shows) in network_groups {
    let bullet_list = format_network_bullets(shows);
    let text = format!(":tv: *{network}*\n{bullet_list}");

    blocks.push(SlackBlock::Context {
      elements: vec![SlackTextObject {
        text_type: "mrkdwn".to_string(),
        text,
        emoji: None,
      }],
    });
  }

  // Footer block
  blocks.push(SlackBlock::Context {
    elements: vec![SlackTextObject {
      text_type: "mrkdwn".to_string(),
      text: "_Data provided by TVMaze API_".to_string(),
      emoji: None,
    }],
  });

  blocks
}

#[cfg(test)]
mod tests {
  use super::*;
  use std::collections::BTreeMap;

  fn make_show(
    id: i64,
    name: &str,
    network: &str,
    airtime: Option<&str>,
    season: i32,
    number: i32,
  ) -> Show {
    Show {
      id,
      name: name.to_string(),
      show_type: "Scripted".to_string(),
      language: Some("English".to_string()),
      genres: vec![],
      network: network.to_string(),
      summary: None,
      airtime: airtime.map(ToString::to_string),
      season,
      number,
    }
  }

  #[test]
  fn test_format_show_bullet_with_airtime() {
    let show = make_show(1, "Industry", "HBO (US)", Some("21:00"), 4, 7);
    assert_eq!(
      format_show_bullet(&show),
      "\u{2022} Industry S04E07 (9:00 PM)"
    );
  }

  #[test]
  fn test_format_show_bullet_without_airtime() {
    let show = make_show(1, "Stream Show", "Netflix", None, 1, 1);
    assert_eq!(format_show_bullet(&show), "\u{2022} Stream Show S01E01");
  }

  #[test]
  fn test_format_episode_range_bullet() {
    let shows = vec![
      make_show(1, "Binge Show", "Netflix", None, 1, 1),
      make_show(1, "Binge Show", "Netflix", None, 1, 2),
      make_show(1, "Binge Show", "Netflix", None, 1, 3),
    ];
    assert_eq!(
      format_episode_range_bullet(&shows),
      "\u{2022} Binge Show S01E01-03"
    );
  }

  #[test]
  fn test_format_slack_blocks_structure() {
    let mut groups: NetworkGroups = BTreeMap::new();
    groups.insert(
      "HBO".to_string(),
      vec![make_show(1, "Industry", "HBO (US)", Some("21:00"), 4, 7)],
    );
    groups.insert(
      "Netflix".to_string(),
      vec![
        make_show(2, "Binge Show", "Netflix", None, 1, 1),
        make_show(2, "Binge Show", "Netflix", None, 1, 2),
        make_show(2, "Binge Show", "Netflix", None, 1, 3),
      ],
    );

    let blocks = format_slack_blocks(&groups, "2026-02-22");

    // Header + 2 networks + footer = 4 blocks
    assert_eq!(blocks.len(), 4);

    // First block is header
    match &blocks[0] {
      SlackBlock::Header { text } => {
        assert_eq!(text.text, "TV Shows for 2026-02-22");
      }
      SlackBlock::Context { .. } => panic!("Expected header block"),
    }

    // Second block is HBO context
    match &blocks[1] {
      SlackBlock::Context { elements } => {
        assert!(elements[0].text.contains(":tv: *HBO*"));
        assert!(elements[0].text.contains("Industry S04E07 (9:00 PM)"));
      }
      SlackBlock::Header { .. } => panic!("Expected context block"),
    }

    // Third block is Netflix context
    match &blocks[2] {
      SlackBlock::Context { elements } => {
        assert!(elements[0].text.contains(":tv: *Netflix*"));
        assert!(elements[0].text.contains("Binge Show S01E01-03"));
      }
      SlackBlock::Header { .. } => panic!("Expected context block"),
    }

    // Last block is footer
    match &blocks[3] {
      SlackBlock::Context { elements } => {
        assert_eq!(elements[0].text, "_Data provided by TVMaze API_");
      }
      SlackBlock::Header { .. } => panic!("Expected footer context block"),
    }
  }

  #[test]
  fn test_multi_episode_with_airtime_separate_bullets() {
    let shows = vec![
      make_show(1, "Show", "HBO (US)", Some("21:00"), 1, 1),
      make_show(1, "Show", "HBO (US)", Some("22:00"), 1, 2),
    ];
    let bullets = format_network_bullets(&shows);
    // Should have two separate bullet lines
    let lines: Vec<&str> = bullets.lines().collect();
    assert_eq!(lines.len(), 2);
    assert!(lines[0].contains("9:00 PM"));
    assert!(lines[1].contains("10:00 PM"));
  }
}
