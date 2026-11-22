//! Native OAuth for the official Monarch MCP service, not its private API.
//!
//! Call [`login`] only from an interactive CLI. Tools use [`access_token`] and
//! must never return its value to a model. All instances for one OS user share
//! credentials and serialize refresh-token rotation with an advisory file lock.
//! [`status`] exposes only credential availability; [`logout`] revokes and erases.
//! Unix storage is private, atomic plaintext (not encrypted); other platforms
//! fail closed until a secure credential backend is implemented.

mod callback;
mod discovery;
mod oauth;
mod storage;

use anyhow::{Result, bail};
use storage::Store;

/// Authorize CodeTether in a browser using a loopback callback and PKCE S256.
///
/// # Arguments
/// * `write` — explicitly request `mcp:write` in addition to default `mcp:read`.
///
/// # Returns
/// `Ok(())` after credentials have been persisted privately for this OS user.
///
/// # Errors
/// Returns a sanitized error on discovery, consent, timeout, or storage failure.
/// The authorization URL is printed to stderr, never returned to tool callers.
///
/// # Examples
/// ```no_run
/// # async fn example() -> anyhow::Result<()> {
/// codetether_monarch_auth::login(false).await?;
/// # Ok(()) }
/// ```
pub async fn login(write: bool) -> Result<()> {
    let store = Store::open()?;
    let _lock = store.lock().await?;
    let client = discovery::client()?;
    discovery::discover(&client).await?;
    let credentials = oauth::authorize(&client, write).await?;
    store.save(&credentials)
}

/// Obtain a bearer token, refreshing under a cross-process lock if necessary.
///
/// # Returns
/// A secret token for the HTTP Authorization header of the pinned Monarch MCP
/// endpoint only. Never log it or include it in tool output or model context.
///
/// # Errors
/// Returns a sanitized error when login is required, refresh fails, or secure
/// storage is unavailable. This function never starts an interactive login.
///
/// # Examples
/// ```no_run
/// # async fn example() -> anyhow::Result<()> {
/// let token = codetether_monarch_auth::access_token().await?;
/// assert!(!token.is_empty()); // Pass only to the Monarch HTTP transport.
/// # Ok(()) }
/// ```
pub async fn access_token() -> Result<String> {
    let store = Store::open()?;
    let _lock = store.lock().await?;
    let Some(mut credentials) = store.load()? else {
        bail!("Monarch is not connected; run codetether login-monarch");
    };
    if !credentials.fresh()? {
        let client = discovery::client()?;
        discovery::discover(&client).await?;
        credentials = oauth::refresh(&client, &credentials).await?;
        // Persist rotation before exposing the new access token.
        store.save(&credentials)?;
    }
    Ok(credentials.access_token)
}

/// Report whether local credentials exist, without revealing secrets.
///
/// # Returns
/// `true` if a valid local credential record exists. This does not contact
/// Monarch and does not prove that a grant is still valid remotely.
///
/// # Errors
/// Returns an error on insecure, unsupported, or corrupt credential storage.
///
/// # Examples
/// ```no_run
/// let connected: bool = codetether_monarch_auth::status()?;
/// # let _ = connected;
/// # Ok::<(), anyhow::Error>(())
/// ```
pub fn status() -> Result<bool> {
    Ok(Store::open()?.load()?.is_some())
}

/// Revoke the remote grant and erase local credentials under the refresh lock.
///
/// # Returns
/// `Ok(())` when revocation and local deletion succeed, or no credentials exist.
/// Local credentials are erased even if remote revocation fails; that failure
/// instructs the user to disconnect CodeTether in Monarch as well.
///
/// # Errors
/// Returns a sanitized storage or remote revocation error. Deleting a file is
/// not forensic secure erasure (snapshots/backups may retain old credentials).
///
/// # Examples
/// ```no_run
/// # async fn example() -> anyhow::Result<()> {
/// codetether_monarch_auth::logout().await?;
/// # Ok(()) }
/// ```
pub async fn logout() -> Result<()> {
    let store = Store::open()?;
    let _lock = store.lock().await?;
    let result = match store.load() {
        Ok(Some(credentials)) => oauth::revoke(&credentials).await,
        Ok(None) => Ok(()),
        Err(error) => Err(error),
    };
    store.erase()?;
    result
}