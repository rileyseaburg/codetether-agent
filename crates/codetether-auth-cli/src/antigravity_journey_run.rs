//! Execute both account entry paths through real transport and storage boundaries.
use super::{count, host::JourneyHost, http, reload, vault};
use crate::antigravity::{
    backend::Backend,
    flow::{self, Host},
    test_host::{MemoryHost, args},
};
use axum::{Router, routing::any};

pub(super) async fn journey(login: bool) {
    let seen = http::Requests::default();
    let app = Router::new()
        .route("/{*path}", any(http::handle))
        .with_state(seen.clone());
    let listener = tokio::net::TcpListener::bind("127.0.0.1:0").await.unwrap();
    let endpoint = format!("http://{}", listener.local_addr().unwrap());
    let google = tokio::spawn(async move {
        axum::serve(listener, app).await.unwrap();
    });
    let (manager, storage) = vault::start(MemoryHost::configured().record).await;
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("jetski-standalone-oauth-token");
    std::fs::write(
        &path,
        r#"{"token":{"access_token":"expired","refresh_token":"grant","expiry_date":0}}"#,
    )
    .unwrap();
    let mut host = JourneyHost {
        backend: Backend(&manager),
        endpoint: &endpoint,
    };
    let imported = flow::run(args(login), Some(&path), |_| None, &mut host)
        .await
        .unwrap();
    assert_eq!(imported, !login);
    let stored = Backend(&manager).load().await.unwrap();
    assert_eq!(stored.extra["client_secret"], "vault-secret");
    reload::complete(stored, &endpoint).await;
    assert_eq!(
        count(&seen, "grant_type=authorization_code"),
        usize::from(login)
    );
    assert_eq!(count(&seen, "grant_type=refresh_token"), 1);
    assert_eq!(count(&seen, "/v1internal:generateContent "), 1);
    google.abort();
    storage.abort();
}
