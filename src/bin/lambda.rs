use lambda_runtime::{Error, LambdaEvent, service_fn};
use serde_json::Value;

use whatsonrustytv::api::client::ReqwestClient;
use whatsonrustytv::config::{
  load_config_from_env, options_from_config, resolve_slack_config_from_env,
};
use whatsonrustytv::run_schedule_pipeline;
use whatsonrustytv::slack::client::send_slack_message;
use whatsonrustytv::slack::formatter::format_slack_blocks;

#[tokio::main]
async fn main() -> Result<(), Error> {
  // Always use JSON logging in Lambda
  let env_filter =
    tracing_subscriber::EnvFilter::try_from_default_env().unwrap_or_else(|_| "info".into());
  tracing_subscriber::fmt()
    .json()
    .with_env_filter(env_filter)
    .with_target(false)
    .init();

  lambda_runtime::run(service_fn(handler)).await
}

async fn handler(event: LambdaEvent<Value>) -> Result<Value, Error> {
  let request_id = &event.context.request_id;
  tracing::info!(request_id, "Lambda invoked");

  match run_handler().await {
    Ok(date) => {
      tracing::info!(request_id, date, "Lambda completed successfully");
      Ok(serde_json::json!({
        "statusCode": 200,
        "body": format!("Schedule sent for {date}")
      }))
    }
    Err(e) => {
      tracing::error!(request_id, error = %e, "Lambda failed");
      Ok(serde_json::json!({
        "statusCode": 500,
        "body": format!("Error: {e}")
      }))
    }
  }
}

async fn run_handler() -> Result<String, Error> {
  let config = load_config_from_env();
  let date_override = std::env::var("DATE").ok();
  let options = options_from_config(&config, date_override.as_deref());
  let date = options.date.clone();

  tracing::debug!(?options, "Resolved options");

  let slack_config = resolve_slack_config_from_env()?;

  let client = ReqwestClient::new();
  let network_groups = run_schedule_pipeline(&client, &options).await?;

  let blocks = format_slack_blocks(&network_groups, &date);
  send_slack_message(&slack_config, blocks, &date).await?;

  Ok(date)
}
