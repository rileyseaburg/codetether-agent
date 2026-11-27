//! One saved-task review contract for native and protected execution.
use crate::{Verdict, VerificationRequest, VerifierAgent};
use codetether_goal_core::{GoalStatus, Task};

/// Independently review the entire saved task without changing its requirements.
///
/// # Arguments
/// * `verifier` — Runtime-selected independent verifier, including its workspace.
/// * `task` — The authoritative stored task, not a replacement from tool input.
/// * `evidence` — The worker's untrusted claim to be checked.
///
/// # Returns
/// The parsed verdict, host-captured execution identity, and original report.
/// Runtime failures become `Verdict::Unavailable`, not substantive rejections.
/// This function does not commit completion or attest that inputs are current;
/// the caller owns snapshot, authority, revision and finalization checks.
///
/// # Examples
/// ```text
/// let (verdict, identity, report) = review_task(&verifier, &saved_task, &claim).await;
/// // Persist only after the owning coordinator rechecks current inputs.
/// ```
pub async fn review_task(
    verifier: &dyn VerifierAgent,
    task: &Task,
    evidence: &str,
) -> (Verdict, String, String) {
    crate::gate::review(verifier, &request(task, evidence)).await
}

pub(crate) fn request(task: &Task, evidence: &str) -> VerificationRequest {
    VerificationRequest {
        objective: task.content.clone(),
        success_criteria: vec![task.content.clone(),
            "Verify the complete saved task against concrete evidence. Check that test preconditions and exercised paths match the requested behavior. Distinguish code inspection, mocked checks, and live delivery. Report unverified behavior. Do not execute production mutations to prove a claim.".into()],
        forbidden: vec![
            "Do not change the task, its requirements, task storage, or session goal during verification.".into(),
            "Do not modify workspace files.".into(),
        ],
        claimed: GoalStatus::Complete,
        evidence: evidence.into(),
    }
}
