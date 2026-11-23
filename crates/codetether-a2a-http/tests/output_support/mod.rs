//! Isolated HTTP endpoint recording output payloads.
use axum::{
    Json, Router,
    http::{HeaderMap, StatusCode},
    routing::post,
};
use codetether_a2a_http::worker::output::Target;
use serde_json::{Value, json};
mod target;
pub async fn server() -> (
    Target,
    tokio::sync::mpsc::UnboundedReceiver<Value>,
    tokio::task::JoinHandle<()>,
) {
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    let app = Router::new()
        .route(
            "/v1/agent/tasks/task/output",
            post(move |headers: HeaderMap, Json(body): Json<Value>| {
                let tx = tx.clone();
                async move {
                    assert_eq!(headers["authorization"], "Bearer synthetic-token");
                    assert_eq!(headers["x-worker-id"], "worker");
                    tx.send(body).unwrap();
                    Json(json!({"success":true,"cursor":7}))
                }
            }),
        )
        .route(
            "/deny/v1/agent/tasks/task/output",
            post(|| async { StatusCode::CONFLICT }),
        )
        .route(
            "/invalid/v1/agent/tasks/task/output",
            post(|| async { Json(json!({"success":true})) }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = listener.local_addr().unwrap();
    let handle = tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    (target::new(address), rx, handle)
}
