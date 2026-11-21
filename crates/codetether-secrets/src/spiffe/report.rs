//! Display-safe SPIRE identity and bundle synchronization report.

use super::SpiffeSource;
use anyhow::Result;
use serde::{Deserialize, Serialize};

/// Non-secret summary of a workload's active SPIRE identity and bundle sync.
///
/// # Examples
/// ```
/// use codetether_secrets::spiffe::SpiffeSyncReport;
///
/// let report = SpiffeSyncReport {
///     spiffe_id: "spiffe://codetether.io/ns/a2a-system/sa/worker".into(),
///     trust_domain: "codetether.io".into(),
///     source: "spire_workload_api",
///     expires_at: Some(1_900_000_000),
///     bundle_synced: true,
///     bundle_trust_domains: vec!["codetether.io".into()],
///     bundle_key_ids: vec!["key-1".into()],
/// };
/// assert!(report.bundle_synced);
/// ```
#[derive(Clone, Debug, Deserialize, Eq, PartialEq, Serialize)]
pub struct SpiffeSyncReport {
    /// Attested `spiffe://` URI from the validated JWT-SVID.
    pub spiffe_id: String,
    /// Validated trust domain of the workload.
    pub trust_domain: String,
    /// `"spire_workload_api"` or `"svid_file"`.
    pub source: &'static str,
    /// SVID expiration timestamp (Unix epoch seconds), if present.
    pub expires_at: Option<u64>,
    /// True when verified against live `FetchJWTBundles` from `spire-server`.
    pub bundle_synced: bool,
    /// Trust domains currently present in the SPIRE bundle set.
    pub bundle_trust_domains: Vec<String>,
    /// Active JWT signing key IDs for this trust domain in the SPIRE bundle.
    pub bundle_key_ids: Vec<String>,
}

/// Synchronize with SPIRE and return only non-secret identity/bundle metadata.
///
/// # Arguments
/// * `source` — Workload API socket or rotated SVID file.
/// * `audience` — Expected JWT-SVID audience (for example `"vault"`).
/// * `trust_domain` — Optional pinned trust domain (for example `"codetether.io"`).
/// * `spiffe_id` — Optional pinned `spiffe://` workload ID.
///
/// # Returns
/// Validated [`SpiffeSyncReport`] with raw SVID material discarded.
///
/// # Errors
/// Returns an error if SPIRE cannot be reached or the SVID/bundle fails validation.
///
/// # Examples
/// ```no_run
/// # async fn example() -> anyhow::Result<()> {
/// use codetether_secrets::spiffe::{SpiffeSource, inspect};
///
/// let src = SpiffeSource::socket("unix:///spiffe-workload-api/spire-agent.sock")?;
/// let report = inspect(&src, "vault", Some("codetether.io"), None).await?;
/// assert_eq!(report.trust_domain, "codetether.io");
/// # Ok(()) }
/// ```
pub async fn inspect(
    source: &SpiffeSource,
    audience: &str,
    trust_domain: Option<&str>,
    spiffe_id: Option<&str>,
) -> Result<SpiffeSyncReport> {
    let acquired = super::acquire::acquire(source, audience, trust_domain, spiffe_id).await?;
    codetether_provenance::bind_runtime_spiffe_id(Some(&acquired.report.spiffe_id));
    Ok(acquired.report)
}
