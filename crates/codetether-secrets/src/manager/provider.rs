//! Secrets manager provider.

use crate::{ProviderSecrets, SecretsManager};
use anyhow::Result;

impl SecretsManager {
    /// Get all secrets for a provider
    ///
    /// # Errors
    /// Returns an error if Kubernetes reauthentication fails; ordinary read failures return `Ok(None)`.
    ///
    /// # Examples
    /// ```
    /// use codetether_secrets::{SecretsManager};
    /// # tokio::runtime::Runtime::new().unwrap().block_on(async {
    /// let manager = SecretsManager::default();
    /// assert!(manager.get_provider_secrets("provider").await.unwrap().is_none());
    /// # });
    /// ```
    pub async fn get_provider_secrets(&self, provider_id: &str) -> Result<Option<ProviderSecrets>> {
        let secret_path = format!("{}/{}", self.path, provider_id);
        self.get_secret_at_path(&secret_path).await
    }
}
