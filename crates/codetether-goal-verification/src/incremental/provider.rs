//! Owner-only independent receipt resolution; worker-selected trust is not accepted.
use super::Requirement;
use anyhow::Result;
use codetether_review_evidence::{ExecutionObservation, ProofLevel};
use serde::Serialize;
/// Already checked prior observations, still requiring the reviewer's scrutiny.
/// # Examples
/// Return only from `ReceiptProvider::candidate` after validating the full bundle.
#[derive(Clone, Debug, Serialize)]
pub struct Candidate {
    /// Immutable bundle identity in the owner-authorized artifact store.
    pub bundle: String,
    /// Actual observations at their original proof category, never a worker report.
    pub observation: ExecutionObservation,
}
/// Runtime-owned receipt authority; methods must independently check current inputs.
///
/// Implementors preserve requirement, signature, namespace, original execution,
/// dependency, artifact, policy and freshness fences. Unknown evidence is not a hit.
/// Whole-journey and interaction nodes always require fresh independent judgment.
/// # Implementors
/// Trusted owner adapters over `codetether_review_evidence::ReceiptBundle`.
#[async_trait::async_trait]
pub trait ReceiptProvider: Send + Sync {
    /// Find applicable evidence, or none; never harvest ambient files or secrets.
    /// # Errors
    /// A storage/authority failure aborts this review, not an inferred approval.
    async fn candidate(&self, requirement: &Requirement) -> Result<Option<Candidate>>;
    /// Recheck the exact selected bundle against current authoritative expectations.
    /// # Errors
    /// Missing, changed, expired, forged or differently scoped evidence is refused.
    async fn recheck(&self, requirement: &Requirement, bundle: &str) -> Result<ProofLevel>;
}
