mod api;
mod cli;
mod config;
mod error;
mod filters;
mod formatters;
mod models;
mod utils;

use anyhow::Result;
use clap::Parser;
use colored::control::set_override;

use crate::api::client::ReqwestClient;
use crate::api::transform::transform_schedule;
use crate::api::tvmaze::{ScheduleItem, network_schedule_url, web_schedule_url};
use crate::cli::CliArgs;
use crate::config::{config_file_path, load_config, merge_options};
use crate::filters::apply_filters;
use crate::formatters::output::render_output;
use crate::formatters::style::{ColoredStyle, PlainStyle, StyleService};
use crate::utils::network::group_by_network;

use api::client::HttpClient;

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
            shows.extend(transform_schedule(&items));
        }
        Err(e) => {
            tracing::error!(error = %e, "Failed to fetch network schedule");
        }
    }

    match web_result {
        Ok(items) => {
            tracing::debug!(count = items.len(), "Web schedule items fetched");
            shows.extend(transform_schedule(&items));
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

    // Select style service
    let style: Box<dyn StyleService> = if no_color {
        Box::new(PlainStyle)
    } else {
        Box::new(ColoredStyle)
    };

    // Render and print output
    let output = render_output(&*style, &network_groups, &options.date);
    for line in &output {
        println!("{line}");
    }

    Ok(())
}
