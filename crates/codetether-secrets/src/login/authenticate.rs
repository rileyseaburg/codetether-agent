//! Build the runtime manager from the selected saved authentication method.
use super::Profile;
use crate::{SecretsManager, VaultConfig};
use anyhow::{Context, Result};

impl Profile {
    /// Authenticate using the saved method without falling back to a stale token.
    /// # Arguments
    /// * `mount` — Optional KV secrets mount.
    /// * `path` — Optional provider-secret prefix.
    /// # Returns
    /// A manager retaining SPIFFE renewal/recovery settings when enrolled.
    /// # Errors
    /// Returns invalid settings, missing credentials, SPIRE, or Vault login errors.
    /// # Examples
    /// ```no_run
    /// # async fn example(profile: codetether_secrets::login::Profile) -> anyhow::Result<()> {
    /// let manager = profile.authenticate(None, None).await?;
    /// assert!(manager.is_connected());
    /// # Ok(()) }
    /// ```
    pub async fn authenticate(
        &self,
        mount: Option<String>,
        path: Option<String>,
    ) -> Result<SecretsManager> {
        if let Some(saved) = &self.spiffe {
            return SecretsManager::from_spiffe(saved.auth(&self.address)?, mount, path).await;
        }
        let token = self
            .token
            .clone()
            .context("Vault login is required; run codetether vault login")?;
        SecretsManager::new(&VaultConfig {
            address: self.address.clone(),
            token,
            mount,
            path,
        })
        .await
    }
}
