//! Attach SPIFFE authentication and on-demand SPIRE resynchronization to [`SecretsManager`].

use super::{SpiffeAuth, SpiffeSyncReport};
use crate::SecretsManager;
use anyhow::Result;
use parking_lot::RwLock as ClientRwLock;
use std::sync::Arc;

impl SecretsManager {
    /// Authenticate to Vault using a SPIRE-synced SPIFFE JWT-SVID.
    ///
    /// # Errors
    /// Returns an error if SPIRE sync or Vault SPIFFE authentication fails.
    ///
    /// # Examples
    /// ```no_run
    /// # async fn example(auth: codetether_secrets::spiffe::SpiffeAuth) -> anyhow::Result<()> {
    /// let manager = codetether_secrets::SecretsManager::from_spiffe(auth, None, None).await?;
    /// assert!(manager.is_connected());
    /// # Ok(()) }
    /// ```
    pub async fn from_spiffe(
        auth: SpiffeAuth,
        mount: Option<String>,
        path: Option<String>,
    ) -> Result<Self> {
        let (client, report) = auth.login().await?;
        tracing::info!(
            spiffe_id = %report.spiffe_id,
            trust_domain = %report.trust_domain,
            bundle_synced = report.bundle_synced,
            source = report.source,
            "Authenticated to Vault via SPIFFE identity synced with SPIRE"
        );
        let manager = Self {
            spiffe_auth: Some(Arc::new(auth)),
            spiffe_report: Arc::new(ClientRwLock::new(Some(report))),
            mount: mount.unwrap_or_else(|| "secret".into()),
            path: path.unwrap_or_else(|| "codetether/providers".into()),
            ..Self::default()
        };
        *manager.client.write() = Some(client);
        Ok(manager.with_renewal())
    }

    /// Latest non-secret SPIRE synchronization report for this manager, if SPIFFE-backed.
    pub fn spiffe_sync_report(&self) -> Option<SpiffeSyncReport> {
        self.spiffe_report.read().clone()
    }

    /// Latest SPIRE-attested `spiffe://` workload ID for this manager, if SPIFFE-backed.
    pub fn spiffe_id(&self) -> Option<String> {
        self.spiffe_report.read().as_ref().map(|r| r.spiffe_id.clone())
    }

    /// Re-synchronize with SPIRE immediately and replace the Vault client token.
    ///
    /// # Errors
    /// Returns an error if SPIRE sync or Vault re-authentication fails.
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
