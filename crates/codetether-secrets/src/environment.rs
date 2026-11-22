//! Interactive-profile resolution followed by existing workload/environment auth.

use super::{SecretsManager, VaultConfig};
use crate::token_file::TokenFileAuth;
use anyhow::{Context, Result};

impl SecretsManager {
    /// Load the active CodeTether login, or workload/environment credentials.
    ///
    /// Resolution order: explicit SPIFFE or AppRole workload auth, saved login
    /// profile, Kubernetes workload auth, `VAULT_TOKEN_FILE`, then `VAULT_TOKEN`.
    ///
    /// # Errors
    /// Returns an error if settings are absent, invalid, or cannot authenticate.
    /// # Examples
    /// ```no_run
    /// # async fn example() -> anyhow::Result<()> {
    /// let manager = codetether_secrets::SecretsManager::from_env().await?;
    /// assert!(manager.is_connected());
    /// # Ok(()) }
    /// ```
    pub async fn from_env() -> Result<Self> {
        let mount = std::env::var("VAULT_MOUNT").ok();
        let path = std::env::var("VAULT_SECRETS_PATH").ok();
        if let Some(auth) = super::spiffe::configured()? {
            return Self::from_spiffe(auth, mount, path).await;
        }
        if let Some(auth) = super::approle::configured()? {
            return Self::from_approle(auth, mount, path).await;
        }
        if let Some(profile) = super::login::selected()? {
            let mut manager = profile.authenticate(mount, path).await?;
            manager.saved_login = true;
            return Ok(manager);
        }
        let address =
            std::env::var("VAULT_ADDR").context("VAULT_ADDR not set; run codetether vault url")?;
        if let Some(manager) =
            super::environment_k8s::authenticate(&address, mount.as_deref(), path.as_deref()).await
        {
            return Ok(manager);
        }
        if let Some(auth) = TokenFileAuth::from_env(&address) {
            return Self::from_token_file(auth, mount, path).await;
        }
        let token = std::env::var("VAULT_TOKEN")
            .context("Vault login is required; run codetether vault login")?;
        Self::new(&VaultConfig {
            address,
            token,
            mount,
            path,
        })
        .await
    }
}
