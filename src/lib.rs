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
use filters::apply_filters;
use models::options::ShowOptions;
use models::show::{NetworkGroups, Show};
use utils::network::group_by_network;

/// Run the full schedule pipeline: fetch → transform → filter → group.
///
/// Returns the filtered shows and their network groupings.
pub async fn run_schedule_pipeline(
  client: &(impl HttpClient + ?Sized),
  options: &ShowOptions,
) -> Result<(Vec<Show>, NetworkGroups)> {
  let network_url = network_schedule_url(&options.date, &options.country);
  let web_url = web_schedule_url(&options.date);

  tracing::debug!(network_url, web_url, "Fetching schedules");

  let (network_result, web_result) = tokio::join!(
    client.get_json::<Vec<ScheduleItem>>(&network_url),
    client.get_json::<Vec<ScheduleItem>>(&web_url),
  );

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

  let filtered = apply_filters(shows, options);
  tracing::debug!(count = filtered.len(), "Shows after filtering");

  let network_groups = group_by_network(&filtered);

  Ok((filtered, network_groups))
}
