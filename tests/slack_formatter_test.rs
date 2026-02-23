mod common;

use common::ShowBuilder;
use whatsonrustytv::slack::formatter::format_slack_blocks;
use whatsonrustytv::slack::types::SlackBlock;
use whatsonrustytv::utils::network::group_by_network;

#[test]
fn test_slack_blocks_from_grouped_shows() {
  let shows = vec![
    ShowBuilder::new()
      .id(1)
      .name("Industry")
      .network("HBO (US)")
      .airtime("21:00")
      .season(4)
      .number(7)
      .build(),
    ShowBuilder::new()
      .id(2)
      .name("Stream Show")
      .network("Netflix")
      .season(1)
      .number(1)
      .build(),
    ShowBuilder::new()
      .id(2)
      .name("Stream Show")
      .network("Netflix")
      .season(1)
      .number(2)
      .build(),
    ShowBuilder::new()
      .id(2)
      .name("Stream Show")
      .network("Netflix")
      .season(1)
      .number(3)
      .build(),
  ];

  let groups = group_by_network(&shows);
  let blocks = format_slack_blocks(&groups, "2026-02-22");

  // Header + HBO + Netflix + Footer = 4
  assert_eq!(blocks.len(), 4);

  // Header
  match &blocks[0] {
    SlackBlock::Header { text } => {
      assert_eq!(text.text, "TV Shows for 2026-02-22");
      assert_eq!(text.text_type, "plain_text");
    }
    SlackBlock::Context { .. } => panic!("Expected header"),
  }

  // HBO network
  match &blocks[1] {
    SlackBlock::Context { elements } => {
      let text = &elements[0].text;
      assert!(text.starts_with(":tv: *HBO*"));
      assert!(text.contains("Industry S04E07 (9:00 PM)"));
    }
    SlackBlock::Header { .. } => panic!("Expected HBO context"),
  }

  // Netflix network with episode range
  match &blocks[2] {
    SlackBlock::Context { elements } => {
      let text = &elements[0].text;
      assert!(text.starts_with(":tv: *Netflix*"));
      assert!(text.contains("Stream Show S01E01-03"));
    }
    SlackBlock::Header { .. } => panic!("Expected Netflix context"),
  }

  // Footer
  match &blocks[3] {
    SlackBlock::Context { elements } => {
      assert_eq!(elements[0].text, "_Data provided by TVMaze API_");
    }
    SlackBlock::Header { .. } => panic!("Expected footer"),
  }
}

#[test]
fn test_slack_blocks_json_serialization() {
  let shows = vec![
    ShowBuilder::new()
      .id(1)
      .name("Test")
      .network("HBO (US)")
      .airtime("20:00")
      .season(1)
      .number(1)
      .build(),
  ];

  let groups = group_by_network(&shows);
  let blocks = format_slack_blocks(&groups, "2026-02-22");

  // Should serialize to valid JSON without errors
  let json = serde_json::to_string_pretty(&blocks).unwrap();
  assert!(json.contains("\"type\": \"header\""));
  assert!(json.contains("\"type\": \"context\""));
  assert!(json.contains("TV Shows for 2026-02-22"));
}
