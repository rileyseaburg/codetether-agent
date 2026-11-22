//! Portable public authentication declarations, imported explicitly by the CLI.
use super::SavedSpiffe;
use serde::{Deserialize, Serialize};

/// Shareable settings; importing these never establishes remote trust.
/// # Examples
/// ```
/// use codetether_secrets::login::{IdentityConfig, IdentityAuth};
/// let config = IdentityConfig {
///     address: "https://vault.example.org".into(),
///     auth: IdentityAuth::Oidc { mount: "oidc".into(), role: "agent".into() },
/// };
/// assert!(config.validate().is_ok());
/// ```
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct IdentityConfig {
    /// Vault endpoint bound to this declaration.
    pub address: String,
    /// Public authentication configuration.
    pub auth: IdentityAuth,
}

/// Device authorization, Vault-managed browser OIDC, or SPIFFE workload identity.
/// Interactive variants never prompt at runtime startup.
/// # Examples
/// ```
/// use codetether_secrets::login::IdentityAuth;
/// let auth = IdentityAuth::Oidc { mount: "oidc".into(), role: "agent".into() };
/// match auth {
///     IdentityAuth::Oidc { .. } => (),
///     IdentityAuth::Device { .. } | IdentityAuth::Spiffe { .. } => unreachable!(),
/// }
/// ```
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "method", rename_all = "snake_case", deny_unknown_fields)]
pub enum IdentityAuth {
    /// Device-enabled public client; Vault must independently trust the issuer.
    Device {
        /// Exact OIDC discovery issuer.
        issuer: String,
        /// Public client ID, not a client secret.
        client_id: String,
        /// Vault JWT authentication mount.
        mount: String,
        /// Least-privileged Vault role.
        role: String,
    },
    /// Browser login; Vault owns the upstream issuer/client configuration.
    Oidc { mount: String, role: String },
    /// Enroll once, then automatically exchange short-lived workload tokens.
    Spiffe { settings: SavedSpiffe },
}
