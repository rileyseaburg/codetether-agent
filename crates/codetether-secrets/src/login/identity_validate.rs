//! Static validation without discovery, enrollment, or changes to remote trust.
use super::{IdentityAuth, IdentityConfig};
use anyhow::Result;

impl IdentityConfig {
    /// Check endpoints and identifiers without contacting servers.
    /// # Arguments
    /// Uses this declaration's address and authentication settings.
    /// # Returns
    /// Success for structurally valid settings, not proof of remote trust.
    /// # Errors
    /// Rejects unsafe URLs, roles and inconsistent identity pins.
    /// # Examples
    /// See [`IdentityConfig`] for a checked declaration.
    pub fn validate(&self) -> Result<()> {
        self.auth.validate(&self.address)
    }
}

impl IdentityAuth {
    /// Validate this method against its containing Vault address.
    /// # Arguments
    /// * `address` — Vault endpoint bound to these settings.
    /// # Returns
    /// Success for structurally valid settings; remote trust remains unverified.
    /// # Errors
    /// Rejects invalid URLs, client IDs, roles, mounts or SPIFFE pins.
    /// # Examples
    /// ```
    /// use codetether_secrets::login::IdentityAuth;
    /// let auth = IdentityAuth::Oidc { mount: "oidc".into(), role: "agent".into() };
    /// assert!(auth.validate("https://vault.example.org").is_ok());
    /// ```
    pub fn validate(&self, address: &str) -> Result<()> {
        super::normalize(address)?;
        match self {
            Self::Device {
                issuer,
                client_id,
                mount,
                role,
            } => {
                super::normalize(issuer)?;
                anyhow::ensure!(
                    !client_id.trim().is_empty() && !client_id.chars().any(char::is_control),
                    "Invalid public client ID"
                );
                super::http::auth_path(mount, role)?;
            }
            Self::Oidc { mount, role } => {
                super::http::auth_path(mount, role)?;
            }
            Self::Spiffe { settings } => {
                settings.auth(address)?;
            }
        }
        Ok(())
    }
}
