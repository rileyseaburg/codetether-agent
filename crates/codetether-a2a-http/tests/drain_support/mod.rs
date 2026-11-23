//! Delayed output acknowledgement and observable release fixture.
use axum::{Json, Router, http::StatusCode, response::IntoResponse, routing::post};
use codetether_a2a_worker_core::output_delivery::Delivery;
use std::sync::Arc;
mod fixture;
pub mod release;
mod target;
pub async fn server(delivery: Arc<Delivery>, reject: bool) -> fixture::Fixture {
    let (tx, rx) = tokio::sync::mpsc::unbounded_channel();
    let gate = Arc::new(tokio::sync::Notify::new());
    let wait = gate.clone();
    let outputs = tx.clone();
    let app = Router::new()
        .route(
            "/v1/agent/tasks/task/output",
            post(move || {
                let gate = wait.clone();
                let tx = outputs.clone();
                async move {
                    tx.send("output").unwrap();
                    if reject {
                        return StatusCode::CONFLICT.into_response();
                    }
                    gate.notified().await;
                    Json(serde_json::json!({"success":true,"cursor":1})).into_response()
                }
            }),
        )
        .route(
            "/v1/worker/tasks/release",
            post(move || {
                let tx = tx.clone();
                async move {
                    tx.send("release").unwrap();
                    Json(serde_json::json!({"success":true}))
                }
            }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let server = format!("http://{}", listener.local_addr().unwrap());
    let handle = tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    (target::new(server, delivery), rx, gate, handle)
}
