//! Explicit comparison that never substitutes cached coverage for a fresh verdict.
use super::{CoverageExecution, PreparedReview};
use crate::{Verdict, VerifierAgent, runtime::Host};
use codetether_goal_core::Task;
use std::path::Path;

/// Separate authoritative fresh output and advisory receipt-aware output.
/// # Examples
/// Call [`review_task_shadow`] only after explicit owner configuration, then
/// retain both reports. The comparison must never replace `fresh_verdict`.
pub struct ShadowReview {
    /// Decision of the ordinary independent full-task review, without receipts.
    pub fresh_verdict: Verdict,
    /// Harness-captured identity for that ordinary review.
    pub fresh_identity: String,
    /// Original full-task report, including rejection or unavailability.
    pub fresh_report: String,
    /// Separate structured observation; carries no task-completion authority.
    pub comparison: CoverageExecution,
}

/// Run the ordinary full review, then explicitly collect a receipt-aware shadow.
/// # Arguments
/// `verifier` must be the owner's ordinary verifier for the same immutable
/// `workspace`. `prepared` comes from trusted owner coverage/receipt authority;
/// `worker_model`, `task` and `evidence` retain their ordinary meanings.
/// # Returns
/// Both results, without committing either to a task or goal. Shadow failure or
/// disagreement never promotes, downgrades, or overwrites the fresh decision.
/// The caller must scope this future to its existing control and total deadline;
/// cancellation drops the in-flight review, not a detached comparison worker.
/// No existing caller is opted in by constructing a coverage plan.
/// # Examples
/// ```text
/// let results = review_task_shadow::<Runtime>(&fresh, model, snapshot, task, claim, &plan).await;
/// // Record comparisons separately; use only the fresh result for normal fencing.
/// ```
pub async fn review_task_shadow<H: Host>(
    verifier: &dyn VerifierAgent,
    worker_model: Option<&str>,
    workspace: &Path,
    task: &Task,
    evidence: &str,
    prepared: &PreparedReview,
) -> ShadowReview {
    let (fresh_verdict, fresh_identity, fresh_report) =
        crate::review_task(verifier, task, evidence).await;
    let comparison =
        crate::runtime::review_receipts::<H>(worker_model, workspace, task, evidence, prepared)
            .await;
    ShadowReview {
        fresh_verdict,
        fresh_identity,
        fresh_report,
        comparison,
    }
}

// Neither result storage nor task mutation belongs to this comparison adapter.
