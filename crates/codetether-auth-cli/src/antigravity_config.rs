//! Resolve an explicitly identified Antigravity application, Vault first.
use anyhow::{Context, Result, bail};
use codetether_provider_gemini_cli::auth::AntigravityOAuthClient;
use codetether_secrets::ProviderSecrets;
use serde_json::Value;

pub(super) fn resolve(
    stored: &ProviderSecrets,
    get: impl Fn(&str) -> Option<String>,
) -> Result<AntigravityOAuthClient> {
    if let Some(config) = stored.extra.get("antigravity_oauth") {
        let object = config
            .as_object()
            .context("Invalid Vault antigravity_oauth configuration")?;
        return pair(object.get("client_id"), object.get("client_secret"));
    }
    if stored.extra.get("oauth_provider").and_then(Value::as_str) == Some("antigravity") {
        return pair(
            stored.extra.get("client_id"),
            stored.extra.get("client_secret"),
        );
    }
    let disabled = get("CODETETHER_DISABLE_ENV_FALLBACK")
        .is_some_and(|v| v == "1" || v.eq_ignore_ascii_case("true"));
    if !disabled {
        let id = get("ANTIGRAVITY_OAUTH_CLIENT_ID");
        let secret = get("ANTIGRAVITY_OAUTH_CLIENT_SECRET");
        if id.is_some() || secret.is_some() {
            return AntigravityOAuthClient::new(
                id.as_deref().unwrap_or(""),
                secret.as_deref().unwrap_or(""),
            );
        }
    }
    bail!(
        "Antigravity application configuration is missing. The deployment administrator must provision antigravity_oauth.client_id and antigravity_oauth.client_secret in the gemini-cli Vault record. Personal-account users do not need to create a Google Cloud OAuth application. See docs/gemini-oauth-configuration.md"
    )
}

fn pair(id: Option<&Value>, secret: Option<&Value>) -> Result<AntigravityOAuthClient> {
    AntigravityOAuthClient::new(
        id.and_then(Value::as_str).unwrap_or(""),
        secret.and_then(Value::as_str).unwrap_or(""),
    )
}

#[cfg(test)]
#[path = "antigravity_config_tests.rs"]
mod tests;
