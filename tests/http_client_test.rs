use serde::Deserialize;
use wiremock::matchers::{method, path};
use wiremock::{Mock, MockServer, ResponseTemplate};

use whatsonrustytv::api::client::{HttpClient, ReqwestClient};

#[derive(Debug, Deserialize, PartialEq)]
struct TestPayload {
  message: String,
}

#[tokio::test]
async fn test_get_json_success() {
  let server = MockServer::start().await;

  Mock::given(method("GET"))
    .and(path("/data"))
    .respond_with(ResponseTemplate::new(200).set_body_json(serde_json::json!({
      "message": "hello"
    })))
    .mount(&server)
    .await;

  let client = ReqwestClient::new();
  let result: TestPayload = client
    .get_json(&format!("{}/data", server.uri()))
    .await
    .unwrap();

  assert_eq!(
    result,
    TestPayload {
      message: "hello".to_string()
    }
  );
}

#[tokio::test]
async fn test_get_json_http_500_returns_error() {
  let server = MockServer::start().await;

  Mock::given(method("GET"))
    .and(path("/error"))
    .respond_with(ResponseTemplate::new(500).set_body_string("Internal Server Error"))
    .mount(&server)
    .await;

  let client = ReqwestClient::new();
  let result: Result<TestPayload, _> = client.get_json(&format!("{}/error", server.uri())).await;

  let err = result.unwrap_err();
  let msg = err.to_string();
  assert!(
    msg.contains("500"),
    "Error should mention status code: {msg}"
  );
}

#[tokio::test]
async fn test_get_json_http_404_returns_error() {
  let server = MockServer::start().await;

  Mock::given(method("GET"))
    .and(path("/missing"))
    .respond_with(ResponseTemplate::new(404).set_body_string("Not Found"))
    .mount(&server)
    .await;

  let client = ReqwestClient::new();
  let result: Result<TestPayload, _> = client.get_json(&format!("{}/missing", server.uri())).await;

  assert!(result.is_err());
  assert!(result.unwrap_err().to_string().contains("404"));
}

#[tokio::test]
async fn test_get_json_malformed_json_returns_error() {
  let server = MockServer::start().await;

  Mock::given(method("GET"))
    .and(path("/bad"))
    .respond_with(ResponseTemplate::new(200).set_body_string("not valid json"))
    .mount(&server)
    .await;

  let client = ReqwestClient::new();
  let result: Result<TestPayload, _> = client.get_json(&format!("{}/bad", server.uri())).await;

  assert!(result.is_err());
}

#[tokio::test]
async fn test_get_json_empty_array() {
  let server = MockServer::start().await;

  Mock::given(method("GET"))
    .and(path("/empty"))
    .respond_with(ResponseTemplate::new(200).set_body_string("[]"))
    .mount(&server)
    .await;

  let client = ReqwestClient::new();
  let result: Vec<TestPayload> = client
    .get_json(&format!("{}/empty", server.uri()))
    .await
    .unwrap();

  assert!(result.is_empty());
}
