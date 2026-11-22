//! Only loopback Vault metadata/data endpoints; never contacts a model endpoint.
use axum::{
    Json, Router,
    http::{HeaderMap, StatusCode},
    routing::any,
};
use serde_json::{Value, json};
pub async fn start() -> (String, tokio::task::JoinHandle<()>) {
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let app = Router::new()
        .route("/v1/secret/metadata/codetether/providers", any(list))
        .route(
            "/v1/secret/data/codetether/providers/openai-codex",
            any(read),
        );
    let task = tokio::spawn(async { axum::serve(listener, app).await.unwrap() });
    (address, task)
}
fn reply(status: StatusCode, mut body: Value) -> (StatusCode, Json<Value>) {
    body["lease_id"] = json!("");
    body["lease_duration"] = json!(0);
    body["renewable"] = json!(false);
    body["request_id"] = json!("fixture");
    (status, Json(body))
}
async fn list(headers: HeaderMap) -> (StatusCode, Json<Value>) {
    if headers
        .get("x-vault-token")
        .is_some_and(|v| v == "fixture-expired")
    {
        return reply(StatusCode::FORBIDDEN, json!({"errors":["fixture denied"]}));
    }
    reply(StatusCode::OK, json!({"data":{"keys":["openai-codex"]}}))
}
async fn read(headers: HeaderMap) -> (StatusCode, Json<Value>) {
    if !headers
        .get("x-vault-token")
        .is_some_and(|v| v == "fixture-good")
    {
        return reply(StatusCode::FORBIDDEN, json!({"errors":["fixture denied"]}));
    }
    reply(
        StatusCode::OK,
        json!({"data": {"data":{"api_key":"fixture-key"}, "metadata":{
            "created_time":"2026-01-01T00:00:00Z", "deletion_time":"", "destroyed":false, "version":1
        }}}),
    )
}
