//! Original requirement nodes, supplied by the owner rather than worker tool JSON.
use codetether_review_evidence::{Digest, ProofLevel};
use serde::Serialize;
/// Type of required coverage; interactions are never inferred from unit receipts.
/// # Examples
/// Use `WholeJourney` once with the original saved task's complete text.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum RequirementKind {
    /// An individually mapped original requirement.
    Requirement,
    /// A required cross-component interaction, mapped explicitly by the owner.
    Interaction,
    /// Fresh independent judgment of the entire original task and combined coverage.
    WholeJourney,
}
/// One immutable owner-derived coverage obligation; construction is not discovery.
/// # Examples
/// Add all original obligations and interactions before calling `CoveragePlan::new`.
#[derive(Clone, Debug, Serialize)]
pub struct Requirement {
    /// Stable original requirement identity.
    pub id: String,
    /// Exact original requirement wording, not a shortened worker restatement.
    pub text: String,
    /// Category required by that original obligation, without inferred promotion.
    pub proof_level: ProofLevel,
    /// Whether this is individual, interaction or combined whole-task coverage.
    pub kind: RequirementKind,
}
impl Requirement {
    /// Hash the exact original wording without trimming or normalization.
    pub fn text_digest(&self) -> String {
        Digest::of(self.text.as_bytes()).hex()
    }
}

// The owner must derive this complete map from saved requirements. The model may
// report against it but cannot supply a replacement coverage map or weaken it.
