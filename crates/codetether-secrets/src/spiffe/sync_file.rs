//! Read and validate a rotated JWT-SVID file written by `spiffe-helper`.

use super::{SpiffeSyncReport, acquire::AcquiredSvid, claims::validate_jwt_svid};
use anyhow::{Result, anyhow, ensure};
use std::path::Path;

pub(super) async fn acquire_file(
    path: &Path,
    audience: &str,
    trust_domain: Option<&str>,
    spiffe_id: Option<&str>,
) -> Result<AcquiredSvid> {
    let raw = tokio::fs::read_to_string(path)
        .await
        .map_err(|_| anyhow!("Could not read SPIFFE JWT-SVID file"))?;
    let svid = raw.trim().to_owned();
    ensure!(!svid.is_empty(), "SPIFFE JWT-SVID file is empty");
    let parsed = validate_jwt_svid(&svid, audience, trust_domain, spiffe_id)?;
    Ok(AcquiredSvid {
        svid,
        report: SpiffeSyncReport {
            spiffe_id: parsed.identity.spiffe_id,
            trust_domain: parsed.identity.trust_domain,
            source: "svid_file",
            expires_at: parsed.expires_at,
            bundle_synced: false,
            bundle_trust_domains: Vec::new(),
            bundle_key_ids: Vec::new(),
        },
    })
}
