//! Local Qwen4 (`llama-server`) provider construction using the shared OpenAI-compatible transport.

use anyhow::Result;
use codetether_provider_core::Provider;
use codetether_provider_openai::{
    OpenAIProvider, QWEN4_DEFAULT_BASE_URL, QWEN4_PROVIDER_NAME, normalize_qwen4_base_url,
};
use codetether_secrets::ProviderSecrets;
use std::sync::Arc;

#[cfg(test)]
mod tests;

pub(crate) fn provider(api_key: Option<&str>, base_url: Option<&str>) -> Result<Arc<dyn Provider>> {
    let key = api_key
        .map(str::trim)
        .filter(|value| !value.is_empty())
        .map(ToOwned::to_owned);
    let raw_url = base_url
        .map(str::trim)
        .filter(|url| !url.is_empty())
        .unwrap_or(QWEN4_DEFAULT_BASE_URL);
    let normalized = normalize_qwen4_base_url(raw_url)?;
    Ok(Arc::new(OpenAIProvider::with_base_url_optional_key(
        key,
        normalized,
        QWEN4_PROVIDER_NAME,
    )?))
}

pub(crate) fn dispatch(secrets: &ProviderSecrets) -> Option<Arc<dyn Provider>> {
    match provider(secrets.api_key.as_deref(), secrets.base_url.as_deref()) {
        Ok(provider) => Some(provider),
        Err(error) => {
            tracing::warn!(
                provider = QWEN4_PROVIDER_NAME,
                %error,
                "Could not initialize local Qwen4 provider"
            );
            None
        }
    }
}
