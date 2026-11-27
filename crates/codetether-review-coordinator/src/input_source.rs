//! Trusted snapshot acquisition, separate from model claims and wire requests.
use codetether_goal_core::review::ReviewRecord;
use codetether_review_evidence::Digest;
use std::path::PathBuf;

/// Owner-prepared immutable execution inputs and their current source binding.
///
/// Construct this only after capturing the complete required input closure.
/// The digest must bind source bytes, dirty/untracked inputs, dependencies,
/// environment and policy, not merely a Git commit or directory name.
/// # Examples
/// ```text
/// ReviewInputs { workspace: owner_snapshot_path, digest: current_input_digest }
/// ```
pub struct ReviewInputs {
    /// Canonical immutable snapshot directory used by the independent verifier.
    pub workspace: PathBuf,
    /// Current input identity, including the source snapshot and its policy.
    pub digest: Digest,
}

/// Runtime-owned input authority; never deserialize this capability from a tool.
///
/// # Implementors
/// The snapshot owner captures real source inputs and retains their immutable
/// execution directory until the review is terminal. Repeated capture for the
/// same unchanged job must return the same binding. Re-evaluate current source
/// inputs on every call so finalization can detect edits, dependency or policy
/// changes. Incomplete, unavailable or unverifiable inputs must return an error.
/// Merely hashing a mutable directory does not satisfy this contract.
#[async_trait::async_trait]
pub trait InputSource: Send + Sync + 'static {
    /// Obtain immutable execution inputs and independently recheck their source.
    /// # Errors
    /// Return capture, authorization, retention or dependency-closure failures.
    async fn capture(&self, job: &ReviewRecord) -> anyhow::Result<ReviewInputs>;
}
