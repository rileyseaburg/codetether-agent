//! Environment resolution for `VAULT_AUTH_METHOD=spiffe`.

use super::{SpiffeAuth, SpiffeSource};
use anyhow::{Context, Result, bail};

fn non_empty_env(name: &str) -> Option<String> {
    std::env::var(name)
        .ok()
        .map(|val| val.trim().to_owned())
        .filter(|val| !val.is_empty())
}

/// Resolve explicit SPIFFE Vault workload authentication from environment variables.
///
/// Activated when `VAULT_AUTH_METHOD=spiffe`. Reads `VAULT_ADDR`,
/// `VAULT_SPIFFE_ROLE` (or `VAULT_ROLE`), `VAULT_AUTH_MOUNT` (default `"spiffe"`),
/// `VAULT_SPIFFE_AUDIENCE` (default `"vault"`), optional
/// `VAULT_SPIFFE_TRUST_DOMAIN`/`SPIFFE_TRUST_DOMAIN`, optional
/// `VAULT_SPIFFE_ID`/`CODETETHER_SPIFFE_ID`, and `VAULT_SPIFFE_SVID_FILE` or
/// `VAULT_SPIFFE_SOCKET`/`SPIFFE_ENDPOINT_SOCKET`.
///
/// # Returns
/// `Ok(None)` unless `VAULT_AUTH_METHOD=spiffe`, else validated [`SpiffeAuth`].
///
/// # Errors
/// Returns an error if `VAULT_AUTH_METHOD=spiffe` is set with missing or invalid variables.
///
/// # Examples
/// ```
/// let configured = codetether_secrets::spiffe::configured().unwrap();
/// assert!(configured.is_none() || configured.is_some());
/// ```
pub fn configured() -> Result<Option<SpiffeAuth>> {
    if std::env::var("VAULT_AUTH_METHOD").as_deref() != Ok("spiffe") {
        return Ok(None);
    }
    let address = non_empty_env("VAULT_ADDR").context("SPIFFE auth requires VAULT_ADDR")?;
    let role = non_empty_env("VAULT_SPIFFE_ROLE")
        .or_else(|| non_empty_env("VAULT_ROLE"))
        .context("SPIFFE auth requires VAULT_SPIFFE_ROLE or VAULT_ROLE")?;
    let mount = non_empty_env("VAULT_AUTH_MOUNT").unwrap_or_else(|| "spiffe".into());
    let audience = non_empty_env("VAULT_SPIFFE_AUDIENCE").unwrap_or_else(|| "vault".into());
    let trust_domain =
        non_empty_env("VAULT_SPIFFE_TRUST_DOMAIN").or_else(|| non_empty_env("SPIFFE_TRUST_DOMAIN"));
    let spiffe_id =
        non_empty_env("VAULT_SPIFFE_ID").or_else(|| non_empty_env("CODETETHER_SPIFFE_ID"));
    let source = if let Some(file) =
        std::env::var_os("VAULT_SPIFFE_SVID_FILE").filter(|path| !path.is_empty())
    {
        SpiffeSource::svid_file(file.into())?
    } else if let Some(sock) =
        non_empty_env("VAULT_SPIFFE_SOCKET").or_else(|| non_empty_env("SPIFFE_ENDPOINT_SOCKET"))
    {
        SpiffeSource::socket(&sock)?
    } else if let Some(sock) = super::default_socket_path() {
        SpiffeSource::Socket(sock)
    } else {
        bail!(
            "SPIFFE auth requires SPIFFE_ENDPOINT_SOCKET, VAULT_SPIFFE_SOCKET, VAULT_SPIFFE_SVID_FILE, or an enrolled SPIRE socket"
        );
    };
    Ok(Some(SpiffeAuth::new(
        &address,
        &role,
        &mount,
        &audience,
        source,
        trust_domain.as_deref(),
        spiffe_id.as_deref(),
    )?))
}
