//! Acquire and validate a SPIFFE JWT-SVID against the live SPIRE bundle set.

use super::{SpiffeSource, SpiffeSyncReport, claims::validate_jwt_svid, workload};
use anyhow::{Result, ensure};
use std::path::Path;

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
        SpiffeSource::Socket(s) => acquire_socket(s, audience, domain, spiffe_id).await,
        SpiffeSource::SvidFile(p) => super::sync_file::acquire_file(p, audience, domain, spiffe_id).await,
    }
}

async fn acquire_socket(
    socket: &Path,
    audience: &str,
    domain: Option<&str>,
    spiffe_id: Option<&str>,
) -> Result<AcquiredSvid> {
    let snap = workload::fetch(socket, audience, spiffe_id).await?;
    let p = validate_jwt_svid(&snap.entry.svid, audience, domain, spiffe_id)?;
    ensure!(snap.entry.spiffe_id == p.identity.spiffe_id, "SPIRE spiffe_id mismatch");
    let (bundle_synced, bundle_trust_domains, bundle_key_ids) = match snap.bundles {
        Some(b) => {
            let kids = b.verify_svid(&p.identity.trust_domain, p.kid.as_deref())?;
            (true, b.trust_domains(), kids)
        }
        None => (false, Vec::new(), Vec::new()),
    };
    let report = SpiffeSyncReport {
        spiffe_id: p.identity.spiffe_id,
        trust_domain: p.identity.trust_domain,
        source: "spire_workload_api",
        expires_at: p.expires_at,
        bundle_synced,
        bundle_trust_domains,
        bundle_key_ids,
    };
    Ok(AcquiredSvid { svid: snap.entry.svid, report })
}
