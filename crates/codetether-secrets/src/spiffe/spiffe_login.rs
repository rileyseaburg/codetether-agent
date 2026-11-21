//! Exchange a SPIRE-synced JWT-SVID for a short-lived Vault client token.

use super::{SpiffeAuth, SpiffeSyncReport, acquire::acquire};
use anyhow::{Result, anyhow, ensure};
use serde::Deserialize;
use std::sync::Arc;
use vaultrs::client::{VaultClient, VaultClientSettingsBuilder};

#[derive(Deserialize)]
struct Reply {
    auth: Auth,
}

#[derive(Deserialize)]
struct Auth {
    client_token: String,
}

impl SpiffeAuth {
    /// Synchronize with SPIRE and exchange the fresh JWT-SVID for a Vault token.
    ///
    /// # Returns
    /// Tuple of `(client_token, sync_report)` without logging credentials.
    ///
    /// # Errors
    /// Returns an error if SPIRE sync, SVID validation, or Vault login fails.
    ///
    /// # Examples
    /// ```no_run
    /// # async fn example(auth: codetether_secrets::spiffe::SpiffeAuth) -> anyhow::Result<()> {
    /// let (_token, report) = auth.exchange_token().await?;
    /// assert!(report.spiffe_id.starts_with("spiffe://"));
    /// # Ok(()) }
    /// ```
    pub async fn exchange_token(&self) -> Result<(String, SpiffeSyncReport)> {
        let acquired = acquire(
            &self.source,
            &self.audience,
            self.trust_domain.as_deref(),
            self.spiffe_id.as_deref(),
        )
        .await?;
        let body = serde_json::json!({"role": self.role, "jwt": acquired.svid});
        let reply: Reply = crate::login::http::post(&self.address, &self.login_path, &body)
            .await
            .map_err(|_| anyhow!("Vault SPIFFE login failed; check role and SPIRE bundle sync"))?;
        ensure!(
            !reply.auth.client_token.is_empty(),
            "Vault SPIFFE login omitted token"
        );
        codetether_provenance::bind_runtime_spiffe_id(Some(&acquired.report.spiffe_id));
        Ok((reply.auth.client_token, acquired.report))
    }

    pub(crate) async fn login(&self) -> Result<(Arc<VaultClient>, SpiffeSyncReport)> {
        let (token, report) = self.exchange_token().await?;
        let settings = VaultClientSettingsBuilder::default()
            .address(&self.address)
            .token(token)
            .build()
            .map_err(|_| anyhow!("Could not configure SPIFFE Vault client"))?;
        let client = VaultClient::new(settings)
            .map_err(|_| anyhow!("Could not create SPIFFE Vault client"))?;
        Ok((Arc::new(client), report))
    }
}
