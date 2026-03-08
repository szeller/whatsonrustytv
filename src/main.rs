use anyhow::Result;
use clap::Parser;
use colored::control::set_override;

use whatsonrustytv::api::client::ReqwestClient;
use whatsonrustytv::cli::CliArgs;
use whatsonrustytv::config::{config_file_path, load_config, merge_options, resolve_slack_config};
use whatsonrustytv::formatters::output::render_output;
use whatsonrustytv::formatters::style::{ColoredStyle, PlainStyle, StyleService};
use whatsonrustytv::run_schedule_pipeline;
use whatsonrustytv::slack::client::send_slack_message;
use whatsonrustytv::slack::formatter::format_slack_blocks;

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
  let env_filter =
    tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| filter.into());
  let json_log =
    args.json_log || std::env::var("LOG_FORMAT").is_ok_and(|v| v.eq_ignore_ascii_case("json"));

  if json_log {
    tracing_subscriber::fmt()
      .json()
      .with_env_filter(env_filter)
      .with_target(false)
      .init();
  } else {
    tracing_subscriber::fmt()
      .with_env_filter(env_filter)
      .with_target(false)
      .init();
  }

  // Load config and merge with CLI args
  let config_path = config_file_path();
  let config = load_config(&config_path)?;
  let options = merge_options(&config, &args);

  tracing::debug!(?options, "Merged options");

  // Run the schedule pipeline
  let client = ReqwestClient::new();
  let network_groups = run_schedule_pipeline(&client, &options).await?;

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
