mod common;

use common::{FakeHttpClient, default_show_options, load_fixture};
use whatsonrustytv::run_schedule_pipeline;

#[tokio::test]
async fn test_pipeline_happy_path() {
  let network_json = load_fixture("network_schedule.json");
  let web_json = load_fixture("web_schedule.json");

  let client = FakeHttpClient::new()
    .on_url_containing("schedule?date=", &network_json)
    .on_url_containing("schedule/streaming?date=", &web_json);

  let options = default_show_options();
  let (shows, groups) = run_schedule_pipeline(&client, &options).await.unwrap();

  // Should have shows from both schedules after filtering
  assert!(!shows.is_empty());
  assert!(!groups.is_empty());
}

#[tokio::test]
async fn test_pipeline_network_failure_still_returns_web() {
  let web_json = load_fixture("web_schedule.json");

  let client = FakeHttpClient::new()
    .on_url_containing_error("schedule?date=", "network fetch failed")
    .on_url_containing("schedule/streaming?date=", &web_json);

  let mut options = default_show_options();
  options.networks = vec!["Netflix".to_string()];

  let (shows, _groups) = run_schedule_pipeline(&client, &options).await.unwrap();
  assert!(shows.iter().all(|s| s.network == "Netflix"));
}

#[tokio::test]
async fn test_pipeline_web_failure_still_returns_network() {
  let network_json = load_fixture("network_schedule.json");

  let client = FakeHttpClient::new()
    .on_url_containing("schedule?date=", &network_json)
    .on_url_containing_error("schedule/streaming?date=", "web fetch failed");

  let mut options = default_show_options();
  options.networks = vec!["HBO".to_string()];

  let (shows, _groups) = run_schedule_pipeline(&client, &options).await.unwrap();
  assert!(shows.iter().any(|s| s.network.contains("HBO")));
}

#[tokio::test]
async fn test_pipeline_both_fail_returns_empty() {
  let client = FakeHttpClient::new()
    .on_url_containing_error("schedule?date=", "network failed")
    .on_url_containing_error("schedule/streaming?date=", "web failed");

  let options = default_show_options();
  let (shows, groups) = run_schedule_pipeline(&client, &options).await.unwrap();

  assert!(shows.is_empty());
  assert!(groups.is_empty());
}

#[tokio::test]
async fn test_pipeline_empty_schedules() {
  let client = FakeHttpClient::new()
    .on_url_containing("schedule?date=", "[]")
    .on_url_containing("schedule/streaming?date=", "[]");

  let options = default_show_options();
  let (shows, groups) = run_schedule_pipeline(&client, &options).await.unwrap();

  assert!(shows.is_empty());
  assert!(groups.is_empty());
}

#[tokio::test]
async fn test_pipeline_malformed_json() {
  let client = FakeHttpClient::new()
    .on_url_containing("schedule?date=", "not valid json")
    .on_url_containing("schedule/streaming?date=", "[]");

  let options = default_show_options();
  // Malformed JSON causes a parse error in FakeHttpClient, treated as fetch failure
  let (shows, _groups) = run_schedule_pipeline(&client, &options).await.unwrap();
  assert!(shows.is_empty());
}

#[tokio::test]
async fn test_pipeline_filters_applied() {
  let network_json = load_fixture("network_schedule.json");

  let client = FakeHttpClient::new()
    .on_url_containing("schedule?date=", &network_json)
    .on_url_containing("schedule/streaming?date=", "[]");

  let mut options = default_show_options();
  // Only allow Scripted shows — should exclude "60 Minutes" (News) and "The Voice" (Reality)
  options.types = vec!["Scripted".to_string()];
  options.networks = vec!["HBO".to_string()];

  let (shows, _groups) = run_schedule_pipeline(&client, &options).await.unwrap();
  assert!(shows.iter().all(|s| s.show_type == "Scripted"));
}

#[tokio::test]
async fn test_pipeline_with_name_exclusion() {
  let network_json = load_fixture("network_schedule.json");

  let client = FakeHttpClient::new()
    .on_url_containing("schedule?date=", &network_json)
    .on_url_containing("schedule/streaming?date=", "[]");

  let mut options = default_show_options();
  options.types = vec![
    "Scripted".to_string(),
    "Reality".to_string(),
    "News".to_string(),
  ];
  options.networks = vec!["HBO".to_string(), "CBS".to_string(), "NBC".to_string()];
  options.exclude_show_names = vec!["60 Minutes".to_string()];
  options.min_airtime = None;

  let (shows, _groups) = run_schedule_pipeline(&client, &options).await.unwrap();
  assert!(shows.iter().all(|s| s.name != "60 Minutes"));
}
