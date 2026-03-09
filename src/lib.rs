pub mod api;
pub mod cli;
pub mod config;
pub mod filters;
pub mod formatters;
pub mod models;
pub mod slack;
pub mod utils;

use anyhow::Result;

use api::client::HttpClient;
use api::transform::transform_schedule;
use api::tvmaze::{ScheduleItem, network_schedule_url, web_schedule_url};
use config::{AppConfig, SlackConfig};
use filters::apply_filters;
use models::options::ShowOptions;
use models::show::NetworkGroups;
use slack::formatter::format_slack_blocks;
use utils::network::group_by_network;

/// Run the full schedule pipeline: fetch → transform → filter → group.
///
/// Returns the network groupings. If one endpoint fails, results from the
/// other are still returned. Returns an error only when both fetches fail.
pub async fn run_schedule_pipeline(
  client: &(impl HttpClient + ?Sized),
  options: &ShowOptions,
) -> Result<NetworkGroups> {
  let network_url = network_schedule_url(&options.date, &options.country);
  let web_url = web_schedule_url(&options.date);

  tracing::debug!(network_url, web_url, "Fetching schedules");

  let (network_result, web_result) = tokio::join!(
    client.get_json::<Vec<ScheduleItem>>(&network_url),
    client.get_json::<Vec<ScheduleItem>>(&web_url),
  );

  let mut shows = Vec::new();
  let mut network_err = None;
  let mut web_err = None;

  match network_result {
    Ok(items) => {
      tracing::debug!(count = items.len(), "Network schedule items fetched");
      let transformed = transform_schedule(&items);
      tracing::debug!(
        input = items.len(),
        output = transformed.len(),
        "Network schedule transformed"
      );
      shows.extend(transformed);
    }
    Err(e) => {
      tracing::error!(error = %e, "Failed to fetch network schedule");
      network_err = Some(e);
    }
  }

  match web_result {
    Ok(items) => {
      tracing::debug!(count = items.len(), "Web schedule items fetched");
      let transformed = transform_schedule(&items);
      tracing::debug!(
        input = items.len(),
        output = transformed.len(),
        "Web schedule transformed"
      );
      shows.extend(transformed);
    }
    Err(e) => {
      tracing::error!(error = %e, "Failed to fetch web schedule");
      web_err = Some(e);
    }
  }

  if let (Some(net_err), Some(web_err)) = (network_err, web_err) {
    anyhow::bail!("Both schedule fetches failed: network: {net_err}, web: {web_err}");
  }

  let filtered = apply_filters(shows, options);
  tracing::debug!(count = filtered.len(), "Shows after filtering");

  Ok(group_by_network(&filtered))
}

/// Result of a successful Lambda handler run.
#[derive(Debug)]
pub struct LambdaResult {
  pub date: String,
  pub show_count: usize,
}

/// Run the Lambda handler logic: pipeline → format → send to Slack.
///
/// Extracted from the Lambda binary for testability. Takes an `HttpClient` so
/// tests can inject `FakeHttpClient`, and an optional `slack_api_url` for
/// pointing at a mock Slack server in tests.
pub async fn run_lambda_handler(
  client: &(impl HttpClient + ?Sized),
  config: &AppConfig,
  slack_config: &SlackConfig,
  date_override: Option<&str>,
  slack_api_url: Option<&str>,
) -> Result<LambdaResult> {
  let options = config::options_from_config(config, date_override);
  let date = options.date.clone();

  tracing::debug!(?options, "Resolved options");

  let network_groups = run_schedule_pipeline(client, &options).await?;

  let show_count: usize = network_groups.values().map(Vec::len).sum();
  let blocks = format_slack_blocks(&network_groups, &date);

  if let Some(url) = slack_api_url {
    slack::client::send_slack_message_to(url, slack_config, blocks, &date).await?;
  } else {
    slack::client::send_slack_message(slack_config, blocks, &date).await?;
  }

  Ok(LambdaResult { date, show_count })
}
