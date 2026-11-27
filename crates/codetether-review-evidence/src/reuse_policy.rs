//! Explicit reuse policy; no ordering or inferred promotion of proof categories.
use crate::{Digest, Fingerprint, Manifest, ProofLevel};

/// Trusted coordinator policy; default requires exact categories and no external reuse.
/// # Examples
/// ```
/// use codetether_review_evidence::ReusePolicy;
/// let policy = ReusePolicy::default();
/// assert!(policy.level_substitutions.is_empty());
/// assert_eq!(policy.external_max_age_secs, None);
/// ```
#[derive(Clone, Debug, Default)]
pub struct ReusePolicy {
    /// Explicit (required, observed) category substitutions. Actual proof is never relabeled.
    pub level_substitutions: Vec<(ProofLevel, ProofLevel)>,
    /// Explicit maximum age for live/platform observations; None requires fresh proof.
    /// This cannot override a receipt's expiry or other mismatches.
    pub external_max_age_secs: Option<u64>,
}
/// Current authoritative expectations; never fill identity fields from an untrusted receipt.
/// `execution_id` is the trusted original verification execution, not a retrying worker's ID.
/// See the crate-level example for the full reuse path.
pub struct ReuseRequest<'a> {
    /// Original requirement identifier.
    pub requirement_id: &'a str,
    /// Required original text digest.
    pub required_text_digest: Digest,
    /// Current source/environment binding.
    pub binding: &'a Fingerprint,
    /// Current authorized manifest; its files are rechecked during validation.
    pub manifest: &'a Manifest,
    /// Authenticated namespace expected to own this receipt.
    pub namespace: &'a str,
    /// Trusted recorded execution identity.
    pub execution_id: &'a str,
    /// Evidence category required by the original task.
    pub required_level: ProofLevel,
    /// Trusted clock, in Unix seconds.
    pub now: u64,
}
