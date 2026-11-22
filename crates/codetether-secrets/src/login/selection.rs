//! Preserve explicit workload/environment precedence over saved login profiles.
use super::Profile;
use anyhow::Result;

/// Select the saved profile unless environment/workload authentication overrides it.
/// # Returns
/// The saved profile, or `None` when absent or explicitly bypassed.
/// # Errors
/// Returns profile read, decryption, or deserialization errors.
/// # Examples
/// ```no_run
/// let profile = codetether_secrets::login::selected()?;
/// # Ok::<(), anyhow::Error>(())
/// ```
pub fn selected() -> Result<Option<Profile>> {
    if bypass_saved() {
        return Ok(None);
    }
    super::load()
}

pub(super) fn bypass_saved() -> bool {
    bypass_values(
        std::env::var("CODETETHER_VAULT_SOURCE").ok().as_deref(),
        std::env::var("VAULT_ROLE").ok().as_deref(),
        std::env::var("VAULT_AUTH_METHOD").ok().as_deref(),
    )
}

pub(super) fn bypass_values(
    source: Option<&str>,
    role: Option<&str>,
    method: Option<&str>,
) -> bool {
    source == Some("env")
        || role.is_some_and(|r| !r.trim().is_empty())
        || matches!(method, Some("approle" | "spiffe"))
}
