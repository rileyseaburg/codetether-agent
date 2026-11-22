//! Loopback-only Vault and locally generated test SVID file.
use axum::{
    Json, Router,
    routing::{get, post},
};
use serde_json::json;

pub(super) async fn server() -> (String, tokio::task::JoinHandle<()>) {
    let app = Router::new()
        .route(
            "/v1/auth/spiffe/login",
            post(|| async { Json(json!({"auth":{"client_token":"fixture-token"}})) }),
        )
        .route(
            "/v1/auth/token/lookup-self",
            get(|| async {
                Json(json!({"data":{"policies":["agent"],"ttl":3600,"renewable":true}}))
            }),
        )
        .route(
            "/v1/sys/capabilities-self",
            post(|| async {
                Json(
                    json!({"data":{"sys/auth":["deny"],"sys/policies/acl":["deny"],
                "sys/mounts":["deny"],"auth/token/create":["deny"]}}),
                )
            }),
        );
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let address = format!("http://{}", listener.local_addr().unwrap());
    let task = tokio::spawn(async {
        axum::serve(listener, app).await.unwrap();
    });
    (address, task)
}
