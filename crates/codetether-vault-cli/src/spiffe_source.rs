//! Resolve SPIFFE Workload API socket or rotated SVID file CLI inputs.

use anyhow::Result;
use codetether_secrets::spiffe::SpiffeSource;
use std::path::PathBuf;

pub(super) fn resolve_source(
    socket: Option<&str>,
    svid_file: Option<&PathBuf>,
) -> Result<SpiffeSource> {
    if let Some(file) = svid_file {
        return SpiffeSource::svid_file(file.clone());
    }
    let sock = socket
        .map(str::trim)
        .filter(|val| !val.is_empty())
        .map(str::to_owned)
        .or_else(|| {
            std::env::var("VAULT_SPIFFE_SOCKET")
                .ok()
                .filter(|val| !val.trim().is_empty())
        });
    match sock {
        Some(endpoint) => SpiffeSource::socket(&endpoint),
        None => codetether_secrets::spiffe::default_socket_path()
            .map(SpiffeSource::Socket)
            .ok_or_else(|| {
                anyhow::anyhow!(
                    "Pass --socket (or set SPIFFE_ENDPOINT_SOCKET) or --svid-file (VAULT_SPIFFE_SVID_FILE)"
                )
            }),
    }
}
