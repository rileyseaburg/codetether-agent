//! Platform boundary for SPIRE Workload API socket queries.

use super::{bundle_set::BundleSet, proto::JwtSvidEntry};
use anyhow::Result;
use std::path::Path;

pub(crate) struct WorkloadSnapshot {
    pub entry: JwtSvidEntry,
    pub bundles: Option<BundleSet>,
}

#[cfg(unix)]
pub(crate) async fn fetch(
    socket: &Path,
    audience: &str,
    spiffe_id: Option<&str>,
) -> Result<WorkloadSnapshot> {
    let (entry, bundles) = super::workload_unix::fetch(socket, audience, spiffe_id).await?;
    Ok(WorkloadSnapshot { entry, bundles })
}

#[cfg(not(unix))]
pub(crate) async fn fetch(
    _socket: &Path,
    _audience: &str,
    _spiffe_id: Option<&str>,
) -> Result<WorkloadSnapshot> {
    anyhow::bail!(
        "SPIRE Unix domain socket Workload API requires Unix; set VAULT_SPIFFE_SVID_FILE on Windows"
    )
}
