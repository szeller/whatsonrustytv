use anyhow::{Context, Result, bail};
use serde::Deserialize;

use crate::config::SlackConfig;
use crate::slack::types::{SlackBlock, SlackMessagePayload};

const SLACK_API_URL: &str = "https://slack.com/api/chat.postMessage";

#[derive(Deserialize)]
struct SlackApiResponse {
  ok: bool,
  error: Option<String>,
}

/// Send a Slack message with Block Kit blocks.
pub async fn send_slack_message(
  config: &SlackConfig,
  blocks: Vec<SlackBlock>,
  date: &str,
) -> Result<()> {
  send_slack_message_to(SLACK_API_URL, config, blocks, date).await
}

/// Send a Slack message to a specific API URL. Exposed for testing.
#[doc(hidden)]
pub async fn send_slack_message_to(
  api_url: &str,
  config: &SlackConfig,
  blocks: Vec<SlackBlock>,
  date: &str,
) -> Result<()> {
  let payload = SlackMessagePayload {
    channel: config.channel_id.clone(),
    text: format!("TV Shows for {date}"),
    blocks: Some(blocks),
    username: Some(config.username.clone()),
    icon_emoji: config.icon_emoji.clone(),
  };

  let client = reqwest::Client::new();
  let response = client
    .post(api_url)
    .bearer_auth(&config.token)
    .json(&payload)
    .send()
    .await
    .context("Failed to send Slack message")?;

  let status = response.status();
  if !status.is_success() {
    bail!("Slack API HTTP {status}");
  }

  let api_response: SlackApiResponse = response
    .json()
    .await
    .context("Failed to parse Slack API response")?;

  if api_response.ok {
    tracing::info!("Slack message sent to channel {}", config.channel_id);
    Ok(())
  } else {
    let error = api_response.error.unwrap_or_else(|| "unknown".to_string());
    tracing::error!(error = %error, "Slack API returned error");
    bail!("Slack API error: {error}")
  }
}
