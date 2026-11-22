//! A single live manager observes explicit saved-login repair.
use crate::contract::{fixture::Fixture, response};
use crate::{ensure_secrets_manager, login};
use serde_json::json;

pub(super) async fn run() {
    assert!(ensure_secrets_manager().await.unwrap().is_none());
    let server = Fixture::new(vec![
        (403, response::error()),
        (403, response::error()),
        (403, response::error()),
        (200, json!({"data":{"keys":["openai-codex"]}})),
        (403, response::error()),
    ])
    .await;
    let mut profile = login::Profile {
        address: server.address.clone(),
        token: None,
        spiffe: None,
        identity: None,
    };
    login::save(&profile).unwrap();
    assert!(ensure_secrets_manager().await.is_err());
    assert!(crate::secrets_manager().is_none());
    profile.token = Some("fixture-expired".into());
    login::save(&profile).unwrap();
    let manager = ensure_secrets_manager().await.unwrap().unwrap();
    let clone = manager.clone();
    assert!(manager.list_configured_providers().await.is_err());
    profile.token = Some("fixture-repaired".into());
    login::save(&profile).unwrap();
    assert_eq!(
        clone.list_configured_providers().await.unwrap(),
        ["openai-codex"]
    );
    assert!(std::sync::Arc::ptr_eq(
        &manager.client().unwrap(),
        &clone.client().unwrap()
    ));
    profile.token = None;
    login::save(&profile).unwrap();
    assert!(manager.list_configured_providers().await.is_err());
    let calls = server.calls.lock().unwrap();
    assert_eq!(calls.requests.len(), 5);
    assert_eq!(
        calls.tokens,
        [
            "fixture-expired",
            "fixture-expired",
            "fixture-expired",
            "fixture-repaired",
            "fixture-repaired"
        ]
    );
}
