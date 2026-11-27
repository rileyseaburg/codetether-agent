//! Vault application selection must not depend on account type or shell state.
use super::resolve;
use codetether_secrets::ProviderSecrets;
use serde_json::json;

#[test]
fn antigravity_vault_pair_wins_without_reading_environment() {
    let mut stored = ProviderSecrets::default();
    let pair = json!({"client_id": "vault-client", "client_secret": "vault-secret"});
    stored.extra.insert("antigravity_oauth".into(), pair);
    let client = resolve(&stored, |_| panic!("must not read environment")).unwrap();
    let url = client.authorization_url("verifier", "state").unwrap();
    assert!(url.contains("client_id=vault-client"));
    assert!(!url.contains("vault-secret"));
    assert!(!format!("{client:?}").contains("vault-secret"));
}

#[test]
fn antigravity_reuses_tagged_pair_but_never_assumes_gemini_is_antigravity() {
    let extra = serde_json::from_value(json!({
        "client_id": "saved-client", "client_secret": "saved-secret"
    }))
    .unwrap();
    let mut stored = ProviderSecrets {
        extra,
        ..ProviderSecrets::default()
    };
    assert!(resolve(&stored, |_| None).is_err());
    stored
        .extra
        .insert("oauth_provider".into(), json!("antigravity"));
    let client = resolve(&stored, |_| None).unwrap();
    let url = client.authorization_url("v", "s").unwrap();
    assert!(url.contains("client_id=saved-client"));
}

#[test]
fn antigravity_partial_vault_configuration_never_borrows_environment_secret() {
    let mut stored = ProviderSecrets::default();
    for value in [
        json!({"client_id": "vault-client"}),
        json!(null),
        json!({"client_id": " ", "client_secret": "vault-secret"}),
    ] {
        stored.extra.insert("antigravity_oauth".into(), value);
        let error = resolve(&stored, |_| panic!("no mixed sources")).unwrap_err();
        assert!(!error.to_string().contains("vault-secret"));
    }
}
