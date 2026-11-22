//! Reauthenticate rejected clients and restart lease maintenance.

use crate::{SecretsManager, auth_refresh_check::token_client};
use anyhow::Result;
use std::sync::Arc;
use vaultrs::client::VaultClient;

impl SecretsManager {
    /// Replace a rejected client from the configured refresh source.
    pub(super) async fn refresh_auth(
        &self,
        rejected: &Arc<VaultClient>,
    ) -> Result<Option<Arc<VaultClient>>> {
        let _lock = self.auth_refresh_lock.lock().await;
        if let Some(current) = self.client()
            && !Arc::ptr_eq(&current, rejected)
        {
            return Ok(Some(current));
        }
        let (client, method) = if self.saved_login {
            (self.refresh_saved_login().await?, "saved_login")
        } else if let Some(auth) = self.spiffe_auth.as_deref() {
            let (client, report) = auth.login().await?;
            *self.spiffe_report.write() = Some(report);
            (client, "spiffe")
        } else if let Some(auth) = self.approle_auth.as_deref() {
            (auth.login().await?, "approle")
        } else if let Some(auth) = self.k8s_auth.as_deref() {
            tracing::warn!("Vault token was rejected; refreshing Kubernetes auth token");
            (Self::login_with_kubernetes(auth).await?, "kubernetes")
        } else if let Some(auth) = self.token_file.as_deref() {
            tracing::warn!(token_file = %auth.path.display(), "Vault token was rejected; re-reading token file");
            let token = crate::token_file::read_token(&auth.path).await?;
            (Arc::new(token_client(&auth.address, &token)?), "token_file")
        } else {
            return Ok(self.client());
        };
        *self.client.write() = Some(client.clone());
        self.renewal.start(Arc::downgrade(&self.client));
        self.clear_cache().await;
        tracing::info!(auth_method = method, "Refreshed Vault token");
        Ok(Some(client))
    }
}
