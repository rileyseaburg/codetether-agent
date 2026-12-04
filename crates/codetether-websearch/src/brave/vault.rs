//! Vault-first credential loading for Brave Search API.
use super::config::{BraveCredentials, env_api_key, env_base_url};
use super::vault_extract::{env_fallback_disabled_from, extract_vault, resolve_with};

/// Primary Vault KV path under the configured mount (`secret/codetether/brave-search`).
pub const BRAVE_VAULT_SECRET_PATH: &str = "codetether/brave-search";

/// Primary Vault provider ID (`{VAULT_MOUNT}/{VAULT_SECRETS_PATH}/brave-search`).
pub const BRAVE_VAULT_PROVIDER_ID: &str = "brave-search";

const VAULT_SECRET_PATHS: [&str; 2] = [BRAVE_VAULT_SECRET_PATH, "codetether/brave"];
const VAULT_PROVIDER_IDS: [&str; 3] = [BRAVE_VAULT_PROVIDER_ID, "brave", "brave_search"];
const DISABLE_ENV_FALLBACK_ENV: &str = "CODETETHER_DISABLE_ENV_FALLBACK";

/// Resolve Brave Search credentials from HashiCorp Vault first, then env vars.
pub(crate) async fn resolve() -> Option<BraveCredentials> {
    let env_url = env_base_url();
    let vault = load_from_vault(env_url.as_deref()).await;
    resolve_with(vault, env_api_key(), env_url, env_fallback_disabled())
}

pub(crate) fn env_fallback_disabled() -> bool {
    let value = std::env::var(DISABLE_ENV_FALLBACK_ENV).ok();
    env_fallback_disabled_from(value.as_deref())
}

async fn load_from_vault(env_url: Option<&str>) -> Option<BraveCredentials> {
    let manager = match codetether_secrets::ensure_secrets_manager().await {
        Ok(Some(mgr)) => mgr,
        Ok(None) => return None,
        Err(error) => {
            tracing::warn!(%error, "Vault unavailable when loading Brave Search API key");
            return None;
        }
    };
    for secret_path in VAULT_SECRET_PATHS {
        if let Ok(Some(secrets)) = manager.get_secret_at_path(secret_path).await
            && let Some(creds) = extract_vault(&secrets, env_url)
        {
            tracing::debug!(path = secret_path, "Brave Search API key loaded from Vault");
            return Some(creds);
        }
    }
    for provider_id in VAULT_PROVIDER_IDS {
        if let Ok(Some(secrets)) = manager.get_provider_secrets(provider_id).await
            && let Some(creds) = extract_vault(&secrets, env_url)
        {
            tracing::debug!(
                provider = provider_id,
                "Brave Search API key loaded from Vault"
            );
            return Some(creds);
        }
    }
    None
}
