//! Read a KV2 secret at an explicit path under the configured mount.
use crate::{ProviderSecrets, SecretsManager, retry};
use anyhow::Result;

impl SecretsManager {
    /// Read a secret from an explicit KV path (for example `"codetether/brave-search"`).
    ///
    /// # Arguments
    /// * `secret_path` - Path relative to the configured KV mount (default `secret`).
    ///
    /// # Returns
    /// The decoded [`ProviderSecrets`] payload, or `None` when disconnected or missing.
    ///
    /// # Errors
    /// Returns an error if Vault reauthentication fails; ordinary read failures return `Ok(None)`.
    ///
    /// # Examples
    /// ```rust
    /// use codetether_secrets::SecretsManager;
    /// # tokio::runtime::Runtime::new().unwrap().block_on(async {
    /// let manager = SecretsManager::default();
    /// assert!(manager.get_secret_at_path("codetether/brave-search").await.unwrap().is_none());
    /// # });
    /// ```
    pub async fn get_secret_at_path(&self, secret_path: &str) -> Result<Option<ProviderSecrets>> {
        let Some(client) = self.client() else {
            return Ok(None);
        };
        let mut result =
            retry::read_secret_with_retry(client.as_ref(), &self.mount, secret_path).await;
        if matches!(result.as_ref().err(), Some(err) if Self::should_refresh_vault_token(err))
            && let Some(client) = self.refresh_auth(&client).await?
        {
            result = retry::read_secret_with_retry(client.as_ref(), &self.mount, secret_path).await;
        }
        match result {
            Ok(secret) => Ok(Some(secret)),
            Err(vaultrs::error::ClientError::APIError { code: 404, .. }) => Ok(None),
            Err(error) => {
                tracing::warn!(path = secret_path, %error, "Failed to fetch Vault secret");
                Ok(None)
            }
        }
    }
}
