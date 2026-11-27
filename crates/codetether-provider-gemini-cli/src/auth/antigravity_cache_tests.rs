//! Cache failures must not leak payloads or silently change application identity.
use super::AntigravityOAuthClient;
use serde_json::json;

#[test]
fn antigravity_cache_rejects_wrong_application_and_missing_tokens() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cache");
    let client = AntigravityOAuthClient::new("expected", "secret").unwrap();
    for token in [
        json!({}),
        json!({"access_token":"token", "client_id":"other"}),
    ] {
        std::fs::write(&path, json!({"token": token}).to_string()).unwrap();
        assert!(client.load_cache(&path).is_err());
    }
}

#[test]
fn antigravity_cache_preserves_known_expiry_and_redacts_invalid_payloads() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("cache");
    let client = AntigravityOAuthClient::new("expected", "secret").unwrap();
    let valid = json!({"token":{"access_token":"token", "expiry_date":123}});
    std::fs::write(&path, valid.to_string()).unwrap();
    assert_eq!(client.load_cache(&path).unwrap().expiry_date, Some(123));
    let invalid = json!({"token":{"access_token":"token", "expiry_date":"sensitive-payload"}});
    std::fs::write(&path, invalid.to_string()).unwrap();
    let error = client.load_cache(&path).unwrap_err();
    assert!(!format!("{error:#}").contains("sensitive-payload"));
}
