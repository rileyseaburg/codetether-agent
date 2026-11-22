//! Non-secret, identity-pinned workload authentication retained across processes.
use crate::spiffe::{SpiffeAuth, SpiffeSource, parse_spiffe_id, validate_trust_domain};
use anyhow::{Result, ensure};
use serde::{Deserialize, Serialize};

/// Saved SPIFFE settings, always bound to the parent profile's Vault address.
/// # Examples
/// ```
/// use codetether_secrets::{login::SavedSpiffe, spiffe::SpiffeSource};
/// let saved = SavedSpiffe {
///     role: "agent".into(), mount: "spiffe".into(), audience: "vault".into(),
///     source: SpiffeSource::socket("unix:///run/spire/agent.sock").unwrap(),
///     trust_domain: "example.org".into(), spiffe_id: "spiffe://example.org/agent".into(),
/// };
/// assert!(saved.auth("https://vault.example.org").is_ok());
/// ```
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct SavedSpiffe {
    /// Least-privileged Vault JWT auth role.
    pub role: String,
    /// Vault authentication mount, not the secrets mount.
    pub mount: String,
    /// Required JWT-SVID audience.
    pub audience: String,
    /// Absolute local socket or rotated SVID file.
    pub source: SpiffeSource,
    /// Trust domain verified during enrollment.
    pub trust_domain: String,
    /// Exact workload identity verified during enrollment.
    pub spiffe_id: String,
}

impl SavedSpiffe {
    /// Validate persisted settings and bind them to a Vault address.
    /// # Arguments
    /// * `address` — Normalized address from the containing login profile.
    /// # Returns
    /// A reauthentication-capable workload configuration, without reading an SVID.
    /// # Errors
    /// Rejects relative sources, invalid roles/addresses, and inconsistent identity pins.
    pub fn auth(&self, address: &str) -> Result<SpiffeAuth> {
        let path = match &self.source {
            SpiffeSource::Socket(path) | SpiffeSource::SvidFile(path) => path,
        };
        ensure!(path.is_absolute(), "Saved SPIFFE source must be absolute");
        let domain = validate_trust_domain(&self.trust_domain)?;
        let identity = parse_spiffe_id(&self.spiffe_id)?;
        ensure!(
            identity.trust_domain == domain,
            "Saved SPIFFE identity/domain mismatch"
        );
        SpiffeAuth::new(
            address,
            &self.role,
            &self.mount,
            &self.audience,
            self.source.clone(),
            Some(&domain),
            Some(&identity.spiffe_id),
        )
    }
}
