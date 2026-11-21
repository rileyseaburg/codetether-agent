//! Parse `SPIFFE_ENDPOINT_SOCKET` values into validated local Unix socket paths.

use anyhow::{Result, ensure};
use std::path::PathBuf;

/// Parse a SPIFFE Workload API Unix socket endpoint into an absolute path.
///
/// Accepts `unix:///abs/path`, `unix:/abs/path`, or a bare `/abs/path`, while
/// rejecting network authorities (`unix://host/path`), queries, fragments, and
/// relative paths.
///
/// # Arguments
/// * `endpoint` — Socket URI or filesystem path.
///
/// # Returns
/// Validated absolute [`PathBuf`] to the local SPIRE agent socket.
///
/// # Errors
/// Returns an error when `endpoint` is empty, non-Unix, relative, or ambiguous.
///
/// # Examples
/// ```
/// use codetether_secrets::spiffe::parse_socket_endpoint;
/// use std::path::Path;
///
/// assert_eq!(
///     parse_socket_endpoint("unix:///spiffe-workload-api/spire-agent.sock").unwrap(),
///     Path::new("/spiffe-workload-api/spire-agent.sock")
/// );
/// assert!(parse_socket_endpoint("unix://remote-host/agent.sock").is_err());
/// assert!(parse_socket_endpoint("tcp://127.0.0.1:8081").is_err());
/// ```
pub fn parse_socket_endpoint(endpoint: &str) -> Result<PathBuf> {
    let endpoint = endpoint.trim();
    ensure!(!endpoint.is_empty(), "SPIFFE socket endpoint is empty");
    ensure!(
        !endpoint.contains(['?', '#']),
        "SPIFFE socket endpoint must not contain query or fragment"
    );
    let raw = endpoint
        .strip_prefix("unix://")
        .or_else(|| endpoint.strip_prefix("unix:"))
        .unwrap_or(endpoint);
    ensure!(
        !raw.contains("://"),
        "SPIFFE Workload API requires a local unix:// socket"
    );
    let path = PathBuf::from(raw);
    ensure!(
        path.is_absolute(),
        "SPIFFE socket path must be an absolute local path"
    );
    Ok(path)
}
