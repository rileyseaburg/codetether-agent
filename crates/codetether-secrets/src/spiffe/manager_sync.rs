//! On-demand SPIRE resynchronization and Vault token replacement on [`SecretsManager`].

use super::SpiffeSyncReport;
use crate::SecretsManager;
use anyhow::Result;
use std::sync::Arc;

impl SecretsManager {
    /// Re-synchronize with SPIRE immediately and replace the Vault client token.
    ///
    /// # Errors
    /// Returns an error if SPIRE sync or Vault re-authentication fails.
    ///
    /// # Examples
    /// ```no_run
    /// # async fn example(manager: codetether_secrets::SecretsManager) -> anyhow::Result<()> {
    /// let _report = manager.sync_spiffe().await?;
    /// # Ok(()) }
    /// ```
    pub async fn sync_spiffe(&self) -> Result<Option<SpiffeSyncReport>> {
        let Some(auth) = self.spiffe_auth.as_deref() else {
            return Ok(None);
        };
        let _lock = self.auth_refresh_lock.lock().await;
        let (client, report) = auth.login().await?;
        *self.client.write() = Some(client);
        *self.spiffe_report.write() = Some(report.clone());
        self.renewal.start(Arc::downgrade(&self.client));
        self.clear_cache().await;
        Ok(Some(report))
    }
}
