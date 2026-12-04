//! Pure extraction and precedence helpers for Brave Vault/env credentials.
use super::config::{
    BRAVE_API_KEY_ENV, BraveCredentials, CODETETHER_BRAVE_API_KEY_ENV, DEFAULT_BASE_URL,
};
use super::vault::BRAVE_VAULT_SECRET_PATH;
use crate::SearchFailure;
use codetether_secrets::ProviderSecrets;

const EXTRA_KEY_FIELDS: [&str; 9] = [
    "BRAVE_API_KEY",
    "BRAVE_SEARCH_API_KEY",
    "brave_api_key",
    "brave_search_api_key",
    "subscription_token",
    "apiKey",
    "token",
    "key",
    "value",
];

pub(crate) fn env_fallback_disabled_from(value: Option<&str>) -> bool {
    value.is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("true"))
}

pub(crate) fn extract_vault(
    secrets: &ProviderSecrets,
    env_url: Option<&str>,
) -> Option<BraveCredentials> {
    let api_key = secrets.api_key.as_deref().and_then(non_empty).or_else(|| {
        EXTRA_KEY_FIELDS
            .into_iter()
            .find_map(|f| secrets.extra.get(f)?.as_str().and_then(non_empty))
    })?;
    let base_url = env_url
        .and_then(non_empty)
        .or_else(|| secrets.base_url.as_deref().and_then(non_empty))
        .unwrap_or_else(|| DEFAULT_BASE_URL.to_string());
    Some(BraveCredentials { api_key, base_url })
}

pub(crate) fn resolve_with(
    vault: Option<BraveCredentials>,
    env_key: Option<String>,
    env_url: Option<String>,
    hardened: bool,
) -> Option<BraveCredentials> {
    vault.or_else(|| {
        (!hardened).then_some(())?;
        Some(BraveCredentials {
            api_key: env_key?,
            base_url: env_url.unwrap_or_else(|| DEFAULT_BASE_URL.to_string()),
        })
    })
}

pub(crate) fn missing_credentials_for(hardened: bool) -> SearchFailure {
    let detail = if hardened {
        format!(
            "Brave Search API key not found in Vault at '{BRAVE_VAULT_SECRET_PATH}' \
             (env fallback disabled via CODETETHER_DISABLE_ENV_FALLBACK)"
        )
    } else {
        format!(
            "Brave Search API key not found in Vault at '{BRAVE_VAULT_SECRET_PATH}' \
             or {BRAVE_API_KEY_ENV} / {CODETETHER_BRAVE_API_KEY_ENV}"
        )
    };
    SearchFailure::Config(detail)
}

fn non_empty(value: &str) -> Option<String> {
    let trimmed = value.trim();
    (!trimmed.is_empty()).then(|| trimmed.to_string())
}
