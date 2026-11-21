//! Dispatch SPIFFE JWT-SVID acquisition across socket and file sources.

use super::{SpiffeSource, SpiffeSyncReport};
use anyhow::Result;

pub(crate) struct AcquiredSvid {
    pub svid: String,
    pub report: SpiffeSyncReport,
}

pub(crate) async fn acquire(
    source: &SpiffeSource,
    audience: &str,
    domain: Option<&str>,
    spiffe_id: Option<&str>,
) -> Result<AcquiredSvid> {
    match source {
        SpiffeSource::Socket(s) => {
            super::acquire_socket::acquire_socket(s, audience, domain, spiffe_id).await
        }
        SpiffeSource::SvidFile(p) => {
            super::sync_file::acquire_file(p, audience, domain, spiffe_id).await
        }
    }
}
