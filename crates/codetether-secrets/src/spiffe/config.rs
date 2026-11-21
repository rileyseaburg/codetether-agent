//! Validated Vault SPIFFE login configuration bound to a SPIRE SVID source.

use super::{SpiffeSource, normalize_vault_address, parse_spiffe_id, validate_trust_domain};
use anyhow::{Result, ensure};

/// Endpoint-bound SPIFFE authentication settings for HashiCorp Vault.
///
/// # Examples
/// ```
/// use codetether_secrets::spiffe::{SpiffeAuth, SpiffeSource};
///
/// let source = SpiffeSource::socket("unix:///spiffe-workload-api/spire-agent.sock").unwrap();
/// let auth = SpiffeAuth::new(
///     "https://vault.spotlessbinco.com",
///     "codetether-worker",
///     "spiffe",
///     "vault",
///     source,
///     Some("codetether.io"),
///     None,
/// ).unwrap();
/// assert_eq!(auth.role(), "codetether-worker");
/// ```
#[derive(Clone)]
pub struct SpiffeAuth {
    pub(super) address: String,
    pub(super) role: String,
    pub(super) login_path: String,
    pub(super) audience: String,
    pub(super) source: SpiffeSource,
    pub(super) trust_domain: Option<String>,
    pub(super) spiffe_id: Option<String>,
}

impl SpiffeAuth {
    /// Construct a validated [`SpiffeAuth`] configuration.
    ///
    /// # Errors
    /// Returns an error when the Vault address, mount, role, audience, trust domain, or SPIFFE ID is invalid.
    pub fn new(
        address: &str,
        role: &str,
        mount: &str,
        audience: &str,
        source: SpiffeSource,
        trust_domain: Option<&str>,
        spiffe_id: Option<&str>,
    ) -> Result<Self> {
        let role = role.trim();
        let audience = audience.trim();
        ensure!(!audience.is_empty(), "SPIFFE JWT audience cannot be empty");
        let trust_domain = trust_domain
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .map(validate_trust_domain)
            .transpose()?;
        let spiffe_id = spiffe_id
            .map(str::trim)
            .filter(|v| !v.is_empty())
            .map(|v| parse_spiffe_id(v).map(|id| id.spiffe_id))
            .transpose()?;
        Ok(Self {
            address: normalize_vault_address(address)?,
            role: role.to_owned(),
            login_path: crate::login::http::auth_path(mount.trim(), role)?,
            audience: audience.to_owned(),
            source,
            trust_domain,
            spiffe_id,
        })
    }

    /// Configured non-administrator Vault role name.
    pub fn role(&self) -> &str {
        &self.role
    }
}
