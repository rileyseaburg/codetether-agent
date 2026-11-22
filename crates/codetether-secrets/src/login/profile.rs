//! URL-bound credential state; intentionally does not implement Debug.

use serde::{Deserialize, Serialize};

/// Saved settings for one active Vault server; tokens never appear in status output.
#[derive(Clone, Serialize, Deserialize)]
pub struct Profile {
    pub address: String,
    #[serde(default)]
    pub token: Option<String>,
    /// Verified workload settings; preferred to tokens when present.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub spiffe: Option<super::SavedSpiffe>,
    /// Public login settings reused by `vault login`, never a startup prompt.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub identity: Option<super::IdentityAuth>,
}

impl Profile {
    /// Profile for `address` with no stored token.
    pub fn without_token(address: String) -> Self {
        Self {
            address,
            token: None,
            spiffe: None,
            identity: None,
        }
    }
}
