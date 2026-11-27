//! Explicit versioned receipt-aware execution; no task mutation or automatic opt-in.
use super::{Host, execute, progress_watch};
use crate::incremental::{CoverageExecution, PreparedReview};
use codetether_goal_core::Task;
use std::path::Path;

/// Run a separate receipt-aware review against the complete original task.
/// # Arguments
/// `prepared` is owner-created coverage and independently checked candidate data.
/// `task` and `evidence` are the saved task and untrusted worker claim respectively.
/// `worker_model` and `workspace` use the same routing and tools as fresh review.
/// # Returns
/// Advisory structured coverage, original response and captured execution identity.
/// Unsupported policy, invalid coverage and execution failures remain unavailable.
/// This does not replace a fresh verdict, commit completion or allocate a new lease.
/// The caller must retain the owning control and original overall review deadline.
/// # Examples
/// ```text
/// let comparison = review_receipts::<Runtime>(model, snapshot, task, evidence, &prepared).await;
/// // Compare only; the ordinary fresh review remains authoritative.
/// ```
pub async fn review_receipts<H: Host>(
    worker_model: Option<&str>,
    workspace: &Path,
    task: &Task,
    evidence: &str,
    prepared: &PreparedReview,
) -> CoverageExecution {
    let request = crate::task_review::request(task, evidence);
    let mut ticket = codetether_verifier_state::observation::shared_observations().start();
    let mut raw = None;
    let report = progress_watch::run(ticket.progress(), async {
        prepared.check_task(task)?;
        let text = execute::run::<H>(
            worker_model,
            workspace,
            &request,
            &mut ticket,
            Some(prepared),
        )
        .await?;
        let result = prepared.validate(task, &text).await;
        raw = Some(text);
        result
    })
    .await;
    let execution = CoverageExecution {
        report,
        identity: ticket.identity(),
        raw,
    };
    ticket.finish_verdict(&execution.verdict());
    execution
}

// No legacy report parsing is used for this policy. Both the original response
// and any failed structured validation remain available to the owning runtime.
