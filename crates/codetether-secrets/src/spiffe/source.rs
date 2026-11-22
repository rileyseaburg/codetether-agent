//! Select how SPIFFE JWT-SVIDs are obtained from SPIRE.

use anyhow::{Result, ensure};
use std::path::PathBuf;

/// Source of short-lived SPIFFE JWT-SVIDs synchronized with SPIRE.
///
/// # Examples
/// ```
/// use codetether_secrets::spiffe::SpiffeSource;
///
/// let sock = SpiffeSource::socket("unix:///spiffe-workload-api/spire-agent.sock").unwrap();
/// match sock {
///     SpiffeSource::Socket(path) => assert!(path.is_absolute()),
///     SpiffeSource::SvidFile(_) => unreachable!(),
/// }
/// ```
#[derive(Clone, Debug, Eq, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(
    tag = "kind",
    content = "path",
    rename_all = "snake_case",
    deny_unknown_fields
)]
pub enum SpiffeSource {
    /// Live SPIRE agent Workload API Unix domain socket (`SpiffeWorkloadAPI`).
    Socket(PathBuf),
    /// Rotated JWT-SVID file written by `spiffe-helper` or a CSI projection.
    SvidFile(PathBuf),
}

impl SpiffeSource {
    /// Build a [`SpiffeSource::Socket`] from a `SPIFFE_ENDPOINT_SOCKET` value.
    ///
    /// # Errors
    /// Returns an error if `endpoint` is not an absolute local Unix socket path.
    pub fn socket(endpoint: &str) -> Result<Self> {
        Ok(Self::Socket(super::parse_socket_endpoint(endpoint)?))
    }

    /// Build a [`SpiffeSource::SvidFile`] from an absolute file path.
    ///
    /// # Errors
    /// Returns an error if `path` is empty or relative.
    pub fn svid_file(path: PathBuf) -> Result<Self> {
        ensure!(
            path.is_absolute(),
            "SPIFFE SVID file path must be an absolute path"
        );
        Ok(Self::SvidFile(path))
    }

    /// Non-secret source label used in status reports and structured logs.
    pub const fn label(&self) -> &'static str {
        match self {
            Self::Socket(_) => "spire_workload_api",
            Self::SvidFile(_) => "svid_file",
        }
    }
}
