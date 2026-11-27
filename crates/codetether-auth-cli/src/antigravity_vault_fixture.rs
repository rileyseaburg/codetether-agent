//! Loopback Vault KV-v2 fixture exercising the production secret adapter.
use axum::{
    Json, Router,
    body::to_bytes,
    extract::{Request, State},
    routing::any,
};
use codetether_secrets::{ProviderSecrets, SecretsManager, VaultConfig};
use serde_json::{Value, json};
use std::sync::{Arc, Mutex};

pub(super) async fn start(
    record: ProviderSecrets,
) -> (SecretsManager, tokio::task::JoinHandle<()>) {
    let state = Arc::new(Mutex::new(serde_json::to_value(record).unwrap()));
    let app = Router::new()
        .route(
            "/v1/secret/data/codetether/providers/gemini-cli",
            any(handle),
        )
        .with_state(state);
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let task = tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    let manager = SecretsManager::new(&VaultConfig {
        address,
        token: "fixture-token".into(),
        ..VaultConfig::default()
    })
    .await
    .unwrap();
    (manager, task)
}

async fn handle(State(state): State<Arc<Mutex<Value>>>, request: Request) -> Json<Value> {
    assert_eq!(request.headers()["x-vault-token"], "fixture-token");
    let get = request.method() == "GET";
    let bytes = to_bytes(request.into_body(), 1024 * 1024).await.unwrap();
    let metadata = json!({"created_time":"2026-11-25T00:00:00Z",
        "deletion_time":"", "destroyed":false, "version":1});
    let mut record = state.lock().unwrap();
    let data = if get {
        json!({"data": *record, "metadata": metadata})
    } else {
        *record = serde_json::from_slice::<Value>(&bytes).unwrap()["data"].clone();
        metadata
    };
    Json(json!({"data": data, "lease_id":"", "lease_duration":0,
        "renewable":false, "request_id":"fixture"}))
}
