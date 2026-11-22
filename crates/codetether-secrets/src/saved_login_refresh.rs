//! Recover long-running consumers after an explicit saved-login change.
use crate::SecretsManager;
use anyhow::{Context, Result};
use std::sync::Arc;
use vaultrs::client::VaultClient;

impl SecretsManager {
    pub(super) async fn refresh_saved_login(&self) -> Result<Arc<VaultClient>> {
        // Never switch to inherited VAULT_TOKEN after logout, corruption, or
        // an explicit change to workload/environment selection.
        let profile = crate::login::selected()?.context(
            "Saved Vault login is no longer selected; reconfigure and restart the server",
        )?;
        let manager = profile
            .authenticate(Some(self.mount.clone()), Some(self.path.clone()))
            .await?;
        let client = manager
            .client()
            .context("Saved Vault login has no client")?;
        *self.spiffe_report.write() = manager.spiffe_sync_report();
        Ok(client)
    }
}
