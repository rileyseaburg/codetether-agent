//! Regression coverage for the credential boundary between login and refresh.
use super::provider_extra;
use codetether_provider_gemini_cli::GeminiCliCredentials;

#[test]
fn antigravity_import_retains_the_matching_application_for_refresh() {
    let credentials = GeminiCliCredentials {
        access_token: Some("fixture-access".into()),
        refresh_token: Some("fixture-refresh".into()),
        client_id: Some("fixture-client".into()),
        client_secret: Some("fixture-secret".into()),
        ..Default::default()
    };
    let stored = provider_extra(credentials, None);
    let reloaded: GeminiCliCredentials =
        serde_json::from_value(serde_json::to_value(stored).unwrap()).unwrap();
    assert_eq!(reloaded.client_id.as_deref(), Some("fixture-client"));
    assert_eq!(reloaded.client_secret.as_deref(), Some("fixture-secret"));
    assert_eq!(reloaded.refresh_token.as_deref(), Some("fixture-refresh"));
}
