//! Builds the provider from the Vault record the same way the factory does.
use codetether_provider_codex::OpenAiCodexProvider;
use codetether_provider_core::Provider;
use codetether_secrets::{ProviderSecrets, SecretsManager};
use std::sync::Arc;

/// Vault provider keys accepted for Codex, in the factory's order.
const KEYS: [&str; 3] = ["openai-codex", "codex", "chatgpt"];

/// The first Codex record Vault holds, with its provider key.
pub async fn record(
    manager: &SecretsManager,
) -> anyhow::Result<Option<(&'static str, ProviderSecrets)>> {
    for key in KEYS {
        if let Some(secrets) = manager.get_provider_secrets(key).await? {
            return Ok(Some((key, secrets)));
        }
    }
    Ok(None)
}

/// API key -> API-key backend; otherwise OAuth credentials with Vault refresh.
pub fn provider(provider_id: &str, secrets: &ProviderSecrets) -> Arc<dyn Provider> {
    if let Some(key) = secrets.api_key.as_deref().filter(|key| !key.is_empty()) {
        return Arc::new(OpenAiCodexProvider::from_api_key(key.to_string()));
    }
    let credentials = codetether_codex_auth::lifecycle::credentials(secrets)
        .expect("Vault record carries OAuth credentials (access_token, refresh_token, expires_at)");
    Arc::new(OpenAiCodexProvider::from_vault_credentials(
        provider_id,
        credentials,
    ))
}

/// Whether the stored access token was already expired; a boolean only.
pub fn access_token_expired(secrets: &ProviderSecrets) -> bool {
    let expires_at = secrets
        .extra
        .get("expires_at")
        .and_then(serde_json::Value::as_u64);
    let now = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .unwrap()
        .as_secs();
    expires_at.is_none_or(|expires_at| expires_at <= now)
}
