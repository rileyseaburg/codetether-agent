//! Strict receipt-aware result schema; JSON parsing alone never establishes a pass.
use codetether_review_evidence::ProofLevel;
use serde::{Deserialize, Serialize};
/// Structured response from an independently executed verifier.
/// # Examples
/// Pass the raw response to `PreparedReview::validate`, not directly to a journal.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct CoverageReport {
    /// Must match the selected charter version exactly.
    pub version: String,
    /// Echo of the entire original-task/coverage binding.
    pub plan_digest: String,
    /// Exactly one decision for every owner-supplied obligation.
    pub decisions: Vec<NodeDecision>,
}
/// One obligation's result, with exact text and observed evidence category.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct NodeDecision {
    /// Original owner-supplied ID, not a model-invented subset.
    pub id: String,
    /// SHA-256 of the original wording.
    pub text_digest: String,
    /// Explicit outcome; absence is not success.
    pub verdict: NodeVerdict,
    /// Actual category, or none when no observation was possible.
    pub proof_level: Option<ProofLevel>,
    /// Fresh work or a specific offered immutable receipt.
    pub evidence: EvidenceUse,
    /// Concise findings, including limitations; not execution authority.
    pub findings: String,
}
/// Per-node outcome; unavailable is distinct from rejection.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum NodeVerdict {
    Pass,
    Fail,
    Unavailable,
}
/// Evidence provenance; a signed receipt does not prove combined coverage.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case", deny_unknown_fields)]
pub enum EvidenceUse {
    /// Fresh independent inspection/execution during this review.
    Fresh,
    /// Independently revalidated offered bundle.
    Receipt { bundle: String },
    /// No observation; cannot justify a pass.
    NotObserved,
}
