//! Trusted host operations kept separate from durable review state.
use codetether_goal_core::{Task, review::ReviewRecord};

/// Result of independent review; never supplied by the task's claimant.
/// # Examples
/// ```
/// let result = codetether_review_coordinator::Outcome {
///     accepted: false, report: "requirement missing".into(), identity: "reviewer".into(),
/// };
/// assert!(!result.accepted);
/// ```
#[derive(Clone, Debug)]
pub struct Outcome {
    /// Whether every required assertion was independently established.
    pub accepted: bool,
    /// Sanitized report retained by the owning journal.
    pub report: String,
    /// Host-resolved reviewer identity, not a model's self-description.
    pub identity: String,
}

/// Independent snapshot and verifier execution supplied by the trusted runtime.
/// # Implementors
/// Implementations must use approved read-only tools, obey runtime controls and
/// existing budgets, and never accept an input digest from the claiming model.
#[async_trait::async_trait]
pub trait Runner: Send + Sync + 'static {
    /// Capture or validate the actual immutable review inputs.
    /// # Errors
    /// Returns snapshot, policy, or authorization errors without secrets.
    async fn snapshot(&self, job: &ReviewRecord) -> anyhow::Result<String>;
    /// Review the saved task against the bound job inputs.
    /// # Errors
    /// Returns unavailable execution or malformed verdict errors.
    async fn verify(&self, task: &Task, job: &ReviewRecord) -> anyhow::Result<Outcome>;
}
