mod common;

use common::ShowBuilder;
use whatsonrustytv::formatters::output::render_output;
use whatsonrustytv::formatters::style::PlainStyle;
use whatsonrustytv::utils::network::group_by_network;

#[test]
fn test_output_includes_header_and_footer() {
  let shows = vec![
    ShowBuilder::new()
      .name("Industry")
      .network("HBO (US)")
      .airtime("21:00")
      .season(4)
      .number(7)
      .build(),
  ];

  let groups = group_by_network(&shows);
  let output = render_output(&PlainStyle, &groups, "2026-02-22");
  let text = output.join("\n");

  assert!(text.contains("WhatsOnTV v"));
  assert!(text.contains("Shows for 2026-02-22"));
  assert!(text.contains("=============================="));
  assert!(text.contains("Data provided by TVMaze API"));
}

#[test]
fn test_shows_grouped_under_correct_network() {
  let shows = vec![
    ShowBuilder::new()
      .id(1)
      .name("HBO Show")
      .network("HBO (US)")
      .airtime("21:00")
      .build(),
    ShowBuilder::new()
      .id(2)
      .name("Netflix Show")
      .network("Netflix")
      .build(),
  ];

  let groups = group_by_network(&shows);
  let output = render_output(&PlainStyle, &groups, "2026-02-22");
  let text = output.join("\n");

  assert!(text.contains("HBO:"));
  assert!(text.contains("Netflix:"));
  assert!(text.contains("HBO Show"));
  assert!(text.contains("Netflix Show"));
}

#[test]
fn test_episode_ranges_consolidated() {
  let shows = vec![
    ShowBuilder::new()
      .id(1)
      .name("Binge Show")
      .network("Netflix")
      .season(1)
      .number(1)
      .build(),
    ShowBuilder::new()
      .id(1)
      .name("Binge Show")
      .network("Netflix")
      .season(1)
      .number(2)
      .build(),
    ShowBuilder::new()
      .id(1)
      .name("Binge Show")
      .network("Netflix")
      .season(1)
      .number(3)
      .build(),
  ];

  let groups = group_by_network(&shows);
  let output = render_output(&PlainStyle, &groups, "2026-02-22");
  let text = output.join("\n");

  assert!(text.contains("S01E01-03"));
}

#[test]
fn test_empty_shows_message() {
  let groups = std::collections::BTreeMap::new();
  let output = render_output(&PlainStyle, &groups, "2026-02-22");
  let text = output.join("\n");

  assert!(text.contains("No shows found"));
}
