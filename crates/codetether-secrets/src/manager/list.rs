//! Secrets manager list.

use crate::SecretsManager;
use anyhow::Result;
use vaultrs::kv2;
impl SecretsManager {
    /// List all providers that have secrets configured
    ///
    /// # Errors
    /// Returns authentication, transport, and server failures. Only a missing
    /// provider prefix (HTTP 404) is an empty catalog, never a rejected login.
    ///
    /// # Examples
    /// ```
    /// use codetether_secrets::{SecretsManager};
    /// # tokio::runtime::Runtime::new().unwrap().block_on(async {
    /// let manager = SecretsManager::default();
    /// assert!(manager.list_configured_providers().await.unwrap().is_empty());
    /// # });
    /// ```
    pub async fn list_configured_providers(&self) -> Result<Vec<String>> {
        let client = match self.client() {
            Some(c) => c,
            None => return Ok(Vec::new()),
        };

        let mut result = kv2::list(client.as_ref(), &self.mount, &self.path).await;
        if matches!(result.as_ref().err(), Some(err) if Self::should_refresh_vault_token(err))
            && let Some(client) = self.refresh_auth(&client).await?
        {
            result = kv2::list(client.as_ref(), &self.mount, &self.path).await;
        }

        match result {
            Ok(keys) => Ok(keys),
            Err(vaultrs::error::ClientError::APIError { code: 404, .. }) => Ok(Vec::new()),
            Err(error) => {
                let status = match error {
                    vaultrs::error::ClientError::APIError { code, .. } => format!("HTTP {code}"),
                    _ => "transport or response error".into(),
                };
                anyhow::bail!(
                    "Vault provider discovery failed ({status}); check `codetether vault status` \
                     and renew the selected login with `codetether vault login` if needed"
                )
            }
        }
    }
}
