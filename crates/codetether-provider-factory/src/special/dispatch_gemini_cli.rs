//! Vault secret dispatch for the Google Gemini CLI (Code Assist) provider.
use codetether_provider_core::Provider;
use codetether_provider_gemini_cli::{GeminiCliCredentials, GeminiCliProvider};
use codetether_secrets::ProviderSecrets;
use std::sync::Arc;

fn extra_str(secrets: &ProviderSecrets, key: &str) -> Option<String> {
    secrets
        .extra
        .get(key)
        .and_then(|v| v.as_str())
        .map(str::trim)
        .filter(|s| !s.is_empty())
        .map(str::to_string)
}

pub(crate) fn dispatch_gemini_cli(secrets: &ProviderSecrets) -> Option<Arc<dyn Provider>> {
    let access_token = extra_str(secrets, "access_token")
        .or_else(|| secrets.api_key.clone().filter(|k| !k.trim().is_empty()));
    let refresh_token = extra_str(secrets, "refresh_token");
    let expiry_date = secrets
        .extra
        .get("expiry_date")
        .and_then(|v| v.as_u64());
    let project_id = extra_str(secrets, "project_id")
        .or_else(|| extra_str(secrets, "cloudaicompanion_project"));
    let creds = GeminiCliCredentials {
        access_token,
        refresh_token,
        expiry_date,
        token_type: extra_str(secrets, "token_type"),
        scope: extra_str(secrets, "scope"),
        project_id,
        client_id: extra_str(secrets, "client_id"),
        client_secret: extra_str(secrets, "client_secret"),
    };
    if !creds.has_usable_token() {
        return None;
    }
    match GeminiCliProvider::from_credentials(creds) {
        Ok(p) => Some(Arc::new(p)),
        Err(e) => {
            tracing::warn!("Failed to init gemini-cli: {e}");
            None
        }
    }
}
