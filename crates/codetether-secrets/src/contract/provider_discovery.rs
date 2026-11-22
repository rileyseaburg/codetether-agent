//! Rejected catalogs must not become successful empty provider registries.
use super::{fixture::Fixture, response};
use serde_json::json;

#[tokio::test]
async fn provider_discovery_distinguishes_missing_prefix_from_rejected_login() {
    let server = Fixture::new(vec![
        (404, response::error()),
        (403, response::error()),
        (403, response::error()),
        (500, response::error()),
        (200, json!({"data":{"keys":["openai-codex"]}})),
    ])
    .await;
    let manager = server.manager().await;
    assert!(
        manager
            .list_configured_providers()
            .await
            .unwrap()
            .is_empty()
    );
    for status in [403, 500] {
        let error = manager.list_configured_providers().await.unwrap_err();
        let message = format!("{error:#}");
        assert!(message.contains(&format!("HTTP {status}")), "{message}");
        assert!(message.contains("codetether vault login"));
        assert!(!message.contains("fixture rejection"));
    }
    assert_eq!(
        manager.list_configured_providers().await.unwrap(),
        ["openai-codex"]
    );
    let calls = server.calls.lock().unwrap();
    assert_eq!(calls.requests.len(), 5);
    assert!(
        calls
            .requests
            .iter()
            .all(|(_, path, _)| path == "/v1/secret/metadata/codetether/providers")
    );
}
