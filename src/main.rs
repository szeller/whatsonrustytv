use anyhow::Result;
use clap::Parser;
use colored::control::set_override;

use whatsonrustytv::api::client::{HttpClient, ReqwestClient};
use whatsonrustytv::api::transform::transform_schedule;
use whatsonrustytv::api::tvmaze::{ScheduleItem, network_schedule_url, web_schedule_url};
use whatsonrustytv::cli::CliArgs;
use whatsonrustytv::config::{config_file_path, load_config, merge_options, resolve_slack_config};
use whatsonrustytv::filters::apply_filters;
use whatsonrustytv::formatters::output::render_output;
use whatsonrustytv::formatters::style::{ColoredStyle, PlainStyle, StyleService};
use whatsonrustytv::slack::client::send_slack_message;
use whatsonrustytv::slack::formatter::format_slack_blocks;
use whatsonrustytv::utils::network::group_by_network;

#[tokio::main]
async fn main() -> Result<()> {
  let args = CliArgs::parse();

  // Handle color control
  let no_color = args.no_color || std::env::var("NO_COLOR").is_ok();
  if no_color {
    set_override(false);
  }

  // Init tracing
  let filter = if args.debug { "debug" } else { "warn" };
  tracing_subscriber::fmt()
    .with_env_filter(
      tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| filter.into()),
    )
    .with_target(false)
    .init();

  // Load config and merge with CLI args
  let config_path = config_file_path();
  let config = load_config(&config_path)?;
  let options = merge_options(&config, &args);

  tracing::debug!(?options, "Merged options");

  // Build HTTP client
  let client = ReqwestClient::new();

  // Fetch both schedules in parallel
  let network_url = network_schedule_url(&options.date, &options.country);
  let web_url = web_schedule_url(&options.date);

  tracing::debug!(network_url, web_url, "Fetching schedules");

  let (network_result, web_result) = tokio::join!(
    client.get_json::<Vec<ScheduleItem>>(&network_url),
    client.get_json::<Vec<ScheduleItem>>(&web_url),
  );

  // Transform raw responses to domain Shows
  let mut shows = Vec::new();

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
    }
  }

  // Apply filter pipeline
  let filtered = apply_filters(shows, &options);
  tracing::debug!(count = filtered.len(), "Shows after filtering");

  // Group by network
  let network_groups = group_by_network(&filtered);

  if args.slack {
    // Slack output
    let slack_config = resolve_slack_config(&config)?;
    let blocks = format_slack_blocks(&network_groups, &options.date);
    send_slack_message(&slack_config, blocks, &options.date).await?;
  } else {
    // Console output
    let style: Box<dyn StyleService> = if no_color {
      Box::new(PlainStyle)
    } else {
      Box::new(ColoredStyle)
    };

    let output = render_output(&*style, &network_groups, &options.date);
    for line in &output {
      println!("{line}");
    }
  }

  Ok(())
}
