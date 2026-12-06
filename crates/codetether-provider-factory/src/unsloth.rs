//! Unsloth Studio remote LLM construction using the shared OpenAI-compatible transport.

use anyhow::{Result, ensure};
use codetether_provider_core::Provider;
use codetether_provider_openai::{
    OpenAIProvider, UNSLOTH_PROVIDER_NAME, normalize_unsloth_base_url,
};
use codetether_secrets::ProviderSecrets;
use std::sync::Arc;

#[cfg(test)]
mod tests;

pub(crate) fn provider(key: &str, base_url: Option<&str>) -> Result<Arc<dyn Provider>> {
    let key = key.trim();
    ensure!(!key.is_empty(), "Unsloth requires a nonempty API key");
    let raw_url = base_url
        .map(str::trim)
        .filter(|url| !url.is_empty())
        .ok_or_else(|| {
            anyhow::anyhow!(
                "Unsloth requires a configured base_url (set base_url in Vault/config or UNSLOTH_BASE_URL)"
            )
        })?;
    let normalized = normalize_unsloth_base_url(raw_url)?;
    Ok(Arc::new(OpenAIProvider::with_base_url(
        key.to_string(),
        normalized,
        UNSLOTH_PROVIDER_NAME,
    )?))
}

pub(crate) fn dispatch(key: &str, secrets: &ProviderSecrets) -> Option<Arc<dyn Provider>> {
    match provider(key, secrets.base_url.as_deref()) {
        Ok(provider) => Some(provider),
        Err(error) => {
            tracing::warn!(
                provider = UNSLOTH_PROVIDER_NAME,
                %error,
                "Could not initialize Unsloth provider"
            );
            None
        }
    }
}
