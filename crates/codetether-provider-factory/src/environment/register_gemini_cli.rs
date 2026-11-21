//! Environment and `~/.gemini/oauth_creds.json` fallback registration for `gemini-cli`.
use crate::Registry;
use codetether_provider_gemini_cli::GeminiCliProvider;
use std::sync::Arc;

pub(super) fn register_gemini_cli(registry: &mut impl Registry) {
    if registry.contains("gemini-cli") {
        return;
    }
    match GeminiCliProvider::from_env_or_cache() {
        Ok(provider) => {
            tracing::info!("Registered gemini-cli from environment or ~/.gemini/oauth_creds.json");
            registry.register(Arc::new(provider));
        }
        Err(_) => {}
    }
}
