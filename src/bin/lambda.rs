use lambda_runtime::{Error, LambdaEvent, service_fn};
use serde_json::Value;

use whatsonrustytv::api::client::ReqwestClient;
use whatsonrustytv::config::{load_config_from_env, resolve_slack_config_from_env};
use whatsonrustytv::run_lambda_handler;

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

  let config = load_config_from_env();
  let slack_config = resolve_slack_config_from_env()?;
  let date_override = std::env::var("DATE").ok();
  let client = ReqwestClient::new();

  let result = run_lambda_handler(
    &client,
    &config,
    &slack_config,
    date_override.as_deref(),
    None,
  )
  .await?;

  tracing::info!(
    request_id,
    date = result.date,
    show_count = result.show_count,
    "Lambda completed successfully"
  );

  Ok(serde_json::json!({
    "statusCode": 200,
    "body": format!("Schedule sent for {} ({} shows)", result.date, result.show_count)
  }))
}
