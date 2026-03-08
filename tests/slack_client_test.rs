use wiremock::matchers::{header, method};
use wiremock::{Mock, MockServer, ResponseTemplate};

use whatsonrustytv::config::SlackConfig;
use whatsonrustytv::slack::client::send_slack_message_to;
use whatsonrustytv::slack::types::{SlackBlock, SlackTextObject};

fn test_slack_config() -> SlackConfig {
  SlackConfig {
    token: "xoxb-test-token".to_string(),
    channel_id: "C123456".to_string(),
    username: "TestBot".to_string(),
    icon_emoji: Some(":tv:".to_string()),
  }
}

fn test_blocks() -> Vec<SlackBlock> {
  vec![SlackBlock::Header {
    text: SlackTextObject {
      text_type: "plain_text".to_string(),
      text: "TV Shows for 2026-03-07".to_string(),
      emoji: Some(true),
    },
  }]
}

#[tokio::test]
async fn test_send_slack_message_success() {
  let server = MockServer::start().await;

  Mock::given(method("POST"))
    .and(header("authorization", "Bearer xoxb-test-token"))
    .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
      "ok": true
    })))
    .expect(1)
    .mount(&server)
    .await;

  let config = test_slack_config();
  let result = send_slack_message_to(&server.uri(), &config, test_blocks(), "2026-03-07").await;

  assert!(result.is_ok());
}

#[tokio::test]
async fn test_send_slack_message_api_error() {
  let server = MockServer::start().await;

  Mock::given(method("POST"))
    .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
      "ok": false,
      "error": "channel_not_found"
    })))
    .mount(&server)
    .await;

  let config = test_slack_config();
  let result = send_slack_message_to(&server.uri(), &config, test_blocks(), "2026-03-07").await;

  let err = result.unwrap_err();
  assert!(
    err.to_string().contains("channel_not_found"),
    "Error should contain API error: {err}"
  );
}

#[tokio::test]
async fn test_send_slack_message_http_failure() {
  let server = MockServer::start().await;

  Mock::given(method("POST"))
    .respond_with(ResponseTemplate::new(500).set_body_string("Internal Server Error"))
    .mount(&server)
    .await;

  let config = test_slack_config();
  let result = send_slack_message_to(&server.uri(), &config, test_blocks(), "2026-03-07").await;

  // HTTP status check catches 500 before JSON parsing is attempted
  let err = result.unwrap_err();
  assert!(
    err.to_string().contains("Slack API HTTP"),
    "Should fail with HTTP status error: {err}"
  );
}

#[tokio::test]
async fn test_send_slack_message_ok_false_unknown_error() {
  let server = MockServer::start().await;

  Mock::given(method("POST"))
    .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
      "ok": false
    })))
    .mount(&server)
    .await;

  let config = test_slack_config();
  let result = send_slack_message_to(&server.uri(), &config, test_blocks(), "2026-03-07").await;

  let err = result.unwrap_err();
  assert!(
    err.to_string().contains("unknown"),
    "Should default to 'unknown' error: {err}"
  );
}
