use serde::Serialize;

/// A Slack Block Kit block.
#[derive(Debug, Serialize)]
#[serde(tag = "type")]
pub enum SlackBlock {
  #[serde(rename = "header")]
  Header { text: SlackTextObject },
  #[serde(rename = "context")]
  Context { elements: Vec<SlackTextObject> },
}

/// A Slack text object (used inside blocks).
#[derive(Debug, Serialize)]
pub struct SlackTextObject {
  #[serde(rename = "type")]
  pub text_type: String,
  pub text: String,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub emoji: Option<bool>,
}

/// The full payload sent to `chat.postMessage`.
#[derive(Debug, Serialize)]
pub struct SlackMessagePayload {
  pub channel: String,
  pub text: String,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub blocks: Option<Vec<SlackBlock>>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub username: Option<String>,
  #[serde(skip_serializing_if = "Option::is_none")]
  pub icon_emoji: Option<String>,
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn test_header_block_serialization() {
    let block = SlackBlock::Header {
      text: SlackTextObject {
        text_type: "plain_text".to_string(),
        text: "TV Shows for 2026-02-22".to_string(),
        emoji: Some(true),
      },
    };
    let json = serde_json::to_value(&block).unwrap();
    assert_eq!(json["type"], "header");
    assert_eq!(json["text"]["type"], "plain_text");
    assert_eq!(json["text"]["text"], "TV Shows for 2026-02-22");
    assert_eq!(json["text"]["emoji"], true);
  }

  #[test]
  fn test_context_block_serialization() {
    let block = SlackBlock::Context {
      elements: vec![SlackTextObject {
        text_type: "mrkdwn".to_string(),
        text: ":tv: *HBO*\n• Industry S04E07 (9:00 PM)".to_string(),
        emoji: None,
      }],
    };
    let json = serde_json::to_value(&block).unwrap();
    assert_eq!(json["type"], "context");
    assert_eq!(json["elements"][0]["type"], "mrkdwn");
    assert!(
      json["elements"][0]["text"]
        .as_str()
        .unwrap()
        .contains(":tv: *HBO*")
    );
    // emoji field should be absent when None
    assert!(json["elements"][0].get("emoji").is_none());
  }

  #[test]
  fn test_message_payload_serialization() {
    let payload = SlackMessagePayload {
      channel: "C12345".to_string(),
      text: "TV Shows for 2026-02-22".to_string(),
      blocks: None,
      username: Some("WhatsOnTV".to_string()),
      icon_emoji: Some(":tv:".to_string()),
    };
    let json = serde_json::to_value(&payload).unwrap();
    assert_eq!(json["channel"], "C12345");
    assert_eq!(json["username"], "WhatsOnTV");
    assert_eq!(json["icon_emoji"], ":tv:");
    // blocks should be absent when None
    assert!(json.get("blocks").is_none());
  }
}
