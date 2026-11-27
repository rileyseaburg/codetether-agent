//! Explicit developer configuration remains optional and policy-controlled.
use super::config::resolve;
use codetether_secrets::ProviderSecrets;

#[test]
fn antigravity_developer_pair_is_used_only_when_allowed() {
    for disabled in [None, Some("0"), Some("1"), Some("TRUE")] {
        let result = resolve(&ProviderSecrets::default(), |key| match key {
            "CODETETHER_DISABLE_ENV_FALLBACK" => disabled.map(str::to_owned),
            "ANTIGRAVITY_OAUTH_CLIENT_ID" => Some("env-id".into()),
            "ANTIGRAVITY_OAUTH_CLIENT_SECRET" => Some("env-secret".into()),
            _ => None,
        });
        assert_eq!(result.is_ok(), disabled.is_none() || disabled == Some("0"));
    }
}

#[test]
fn antigravity_partial_pair_is_rejected_without_echoing_values() {
    let error = resolve(&ProviderSecrets::default(), |key| match key {
        "ANTIGRAVITY_OAUTH_CLIENT_SECRET" => Some("fixture-sensitive-value".into()),
        _ => None,
    })
    .unwrap_err()
    .to_string();
    assert!(!error.contains("fixture-sensitive-value"));
}

#[test]
fn antigravity_missing_setup_explains_the_deployment_gap() {
    let error = resolve(&ProviderSecrets::default(), |_| None)
        .unwrap_err()
        .to_string();
    assert!(error.contains("deployment administrator"));
    assert!(error.contains("do not need to create"));
    assert!(error.contains("antigravity_oauth.client_id"));
}
