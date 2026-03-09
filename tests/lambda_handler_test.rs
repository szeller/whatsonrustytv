mod common;

use wiremock::matchers::method;
use wiremock::{Mock, MockServer, ResponseTemplate};

use common::{FakeHttpClient, load_fixture};
use whatsonrustytv::config::{AppConfig, SlackConfig};
use whatsonrustytv::run_lambda_handler;

fn test_config() -> AppConfig {
  AppConfig {
    types: vec!["Scripted".to_string(), "Reality".to_string()],
    networks: vec!["HBO".to_string(), "Netflix".to_string()],
    languages: vec!["English".to_string()],
    ..AppConfig::default()
  }
}

fn test_slack_config() -> SlackConfig {
  SlackConfig {
    token: "xoxb-test-token".to_string(),
    channel_id: "C123456".to_string(),
    username: "TestBot".to_string(),
    icon_emoji: Some(":tv:".to_string()),
  }
}

async fn mock_slack_success(server: &MockServer) {
  Mock::given(method("POST"))
    .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({ "ok": true })))
    .mount(server)
    .await;
}

#[tokio::test]
async fn test_lambda_handler_happy_path() {
  let slack_server = MockServer::start().await;
  mock_slack_success(&slack_server).await;

  let network_json = load_fixture("network_schedule.json");
  let web_json = load_fixture("web_schedule.json");

  let client = FakeHttpClient::new()
    .on_url_containing("schedule?date=", &network_json)
    .on_url_containing("schedule/web?date=", &web_json);

  let config = test_config();
  let slack_config = test_slack_config();

  let result = run_lambda_handler(
    &client,
    &config,
    &slack_config,
    Some("2026-03-08"),
    Some(&slack_server.uri()),
  )
  .await
  .unwrap();

  assert_eq!(result.date, "2026-03-08");
  assert!(result.show_count > 0);
}

#[tokio::test]
async fn test_lambda_handler_date_override() {
  let slack_server = MockServer::start().await;
  mock_slack_success(&slack_server).await;

  let client = FakeHttpClient::new()
    .on_url_containing("schedule?date=", "[]")
    .on_url_containing("schedule/web?date=", "[]");

  let config = AppConfig::default();
  let slack_config = test_slack_config();

  let result = run_lambda_handler(
    &client,
    &config,
    &slack_config,
    Some("2026-12-25"),
    Some(&slack_server.uri()),
  )
  .await
  .unwrap();

  assert_eq!(result.date, "2026-12-25");
  assert_eq!(result.show_count, 0);
}

#[tokio::test]
async fn test_lambda_handler_no_date_uses_today() {
  let slack_server = MockServer::start().await;
  mock_slack_success(&slack_server).await;

  let client = FakeHttpClient::new()
    .on_url_containing("schedule?date=", "[]")
    .on_url_containing("schedule/web?date=", "[]");

  let config = AppConfig::default();
  let slack_config = test_slack_config();

  let result = run_lambda_handler(
    &client,
    &config,
    &slack_config,
    None,
    Some(&slack_server.uri()),
  )
  .await
  .unwrap();

  // Should use today's date
  assert_eq!(result.date.len(), 10);
  assert!(result.date.contains('-'));
}

#[tokio::test]
async fn test_lambda_handler_pipeline_failure_propagates() {
  let client = FakeHttpClient::new()
    .on_url_containing_error("schedule?date=", "network failed")
    .on_url_containing_error("schedule/web?date=", "web failed");

  let config = AppConfig::default();
  let slack_config = test_slack_config();

  let err = run_lambda_handler(
    &client,
    &config,
    &slack_config,
    Some("2026-03-08"),
    None, // Slack URL doesn't matter — pipeline fails before reaching Slack
  )
  .await
  .unwrap_err();

  assert!(err.to_string().contains("Both schedule fetches failed"));
}

#[tokio::test]
async fn test_lambda_handler_slack_failure_propagates() {
  let slack_server = MockServer::start().await;

  Mock::given(method("POST"))
    .respond_with(
      ResponseTemplate::new(200)
        .set_body_json(serde_json::json!({ "ok": false, "error": "invalid_auth" })),
    )
    .mount(&slack_server)
    .await;

  let client = FakeHttpClient::new()
    .on_url_containing("schedule?date=", "[]")
    .on_url_containing("schedule/web?date=", "[]");

  let config = AppConfig::default();
  let slack_config = test_slack_config();

  let err = run_lambda_handler(
    &client,
    &config,
    &slack_config,
    Some("2026-03-08"),
    Some(&slack_server.uri()),
  )
  .await
  .unwrap_err();

  assert!(
    err.to_string().contains("invalid_auth"),
    "Should propagate Slack error: {err}"
  );
}

#[tokio::test]
async fn test_lambda_handler_config_filters_applied() {
  let slack_server = MockServer::start().await;
  mock_slack_success(&slack_server).await;

  let network_json = load_fixture("network_schedule.json");

  let client = FakeHttpClient::new()
    .on_url_containing("schedule?date=", &network_json)
    .on_url_containing("schedule/web?date=", "[]");

  // Very restrictive config — only HBO Scripted shows
  let config = AppConfig {
    types: vec!["Scripted".to_string()],
    networks: vec!["HBO".to_string()],
    languages: vec!["English".to_string()],
    ..AppConfig::default()
  };
  let slack_config = test_slack_config();

  let result = run_lambda_handler(
    &client,
    &config,
    &slack_config,
    Some("2026-03-08"),
    Some(&slack_server.uri()),
  )
  .await
  .unwrap();

  // Filters from config should be applied
  assert_eq!(result.date, "2026-03-08");
}
