//! Vault secret dispatch for the Google Gemini CLI (Code Assist) provider.
use codetether_provider_core::Provider;
use codetether_provider_gemini_cli::{GeminiCliCredentials, GeminiCliProvider};
use codetether_secrets::ProviderSecrets;
use std::sync::Arc;

pub(crate) fn dispatch_gemini_cli(secrets: &ProviderSecrets) -> Option<Arc<dyn Provider>> {
    let creds =
        GeminiCliCredentials::from_provider_fields(&secrets.extra, secrets.api_key.as_deref());
    if !creds.has_usable_token() {
        return None;
    }
    match GeminiCliProvider::from_credentials(creds) {
        Ok(p) => Some(Arc::new(p)),
        Err(e) => {
            tracing::warn!(error = %e, "Failed to init gemini-cli");
            None
        }
    }
}
