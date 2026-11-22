//! Retry late credential setup without caching initialization failures.
use super::SECRETS_MANAGER;
use crate::SecretsManager;
use anyhow::Result;

/// Initialize a configured manager, or leave an unconfigured process retryable.
///
/// # Arguments
/// Reads the selected saved login and Vault environment configuration.
/// # Returns
/// The existing/new shared manager, or `None` when Vault is not configured.
/// Existing managers are never replaced; rejected saved logins refresh on use.
/// # Errors
/// Returns profile, configuration, or authentication errors instead of silently
/// treating a broken configured Vault as an absent Vault.
/// # Examples
/// ```no_run
/// # async fn example() -> anyhow::Result<()> {
/// let manager = codetether_secrets::ensure_secrets_manager().await?;
/// if let Some(manager) = manager { assert!(manager.is_connected()); }
/// # Ok(()) }
/// ```
pub async fn ensure_secrets_manager() -> Result<Option<&'static SecretsManager>> {
    if let Some(manager) = SECRETS_MANAGER.get() {
        return Ok(Some(manager));
    }
    let configured = crate::login::selected()?.is_some()
        || [
            "VAULT_ADDR",
            "VAULT_AUTH_METHOD",
            "VAULT_ROLE",
            "VAULT_TOKEN",
            "VAULT_TOKEN_FILE",
            "VAULT_SPIFFE_SOCKET",
            "SPIFFE_ENDPOINT_SOCKET",
        ]
        .iter()
        .any(|name| std::env::var(name).is_ok_and(|value| !value.trim().is_empty()));
    if !configured {
        return Ok(None);
    }
    SECRETS_MANAGER
        .get_or_try_init(SecretsManager::from_env)
        .await
        .map(Some)
}
