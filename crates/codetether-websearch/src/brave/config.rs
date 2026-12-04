//! Environment variables, credentials, and request headers for Brave Search API.
use super::vault::env_fallback_disabled;
use super::vault_extract::missing_credentials_for;
use crate::SearchFailure;

/// Canonical environment variable holding the Brave Search API key.
pub const BRAVE_API_KEY_ENV: &str = "BRAVE_API_KEY";

/// CodeTether-prefixed override for the Brave Search API key.
pub const CODETETHER_BRAVE_API_KEY_ENV: &str = "CODETETHER_BRAVE_API_KEY";

/// Alternate environment variable name used in Brave Search API examples.
pub const BRAVE_SEARCH_API_KEY_ENV: &str = "BRAVE_SEARCH_API_KEY";

/// Optional base URL override for Brave Search API (useful for proxies/tests).
pub const BRAVE_API_URL_ENV: &str = "CODETETHER_BRAVE_API_URL";

/// Default Brave Search API origin.
pub(crate) const DEFAULT_BASE_URL: &str = "https://api.search.brave.com";

/// Resolved Brave Search API key and endpoint base URL.
#[derive(Clone, PartialEq, Eq)]
pub(crate) struct BraveCredentials {
    pub(crate) api_key: String,
    pub(crate) base_url: String,
}

/// Return the first non-empty Brave API key from supported env vars.
pub(crate) fn env_api_key() -> Option<String> {
    [
        CODETETHER_BRAVE_API_KEY_ENV,
        BRAVE_API_KEY_ENV,
        BRAVE_SEARCH_API_KEY_ENV,
    ]
    .into_iter()
    .find_map(|name| {
        let value = std::env::var(name).ok()?;
        let trimmed = value.trim();
        (!trimmed.is_empty()).then(|| trimmed.to_string())
    })
}

/// Configured Brave API base URL override from [`BRAVE_API_URL_ENV`], if set.
pub(crate) fn env_base_url() -> Option<String> {
    std::env::var(BRAVE_API_URL_ENV)
        .ok()
        .map(|v| v.trim().to_string())
        .filter(|v| !v.is_empty())
}

/// Return a config failure explaining how to configure the Brave API key.
pub(crate) fn missing_credentials() -> SearchFailure {
    missing_credentials_for(env_fallback_disabled())
}

/// Required JSON and authentication headers for Brave Search API requests.
pub(crate) fn headers(api_key: String) -> Vec<(&'static str, String)> {
    vec![
        ("accept", "application/json".to_string()),
        ("x-subscription-token", api_key),
    ]
}
