//! Explicit native receipt-aware comparisons; ordinary verification stays default.
use codetether_goal_core::Task;
use codetether_goal_verification::{
    VerifierAgent,
    incremental::{PreparedReview, ShadowReview},
};
use std::path::Path;

/// Run both policies through the native application runtime without enabling reuse.
/// # Arguments
/// `verifier` is the ordinary fresh verifier for this same `workspace` and model.
/// `task` and `evidence` preserve the saved task and untrusted worker claim.
/// `prepared` comes only from the trusted owner, not tool JSON or model output.
/// # Returns
/// Separate full-review and shadow results; the shadow cannot authorize completion.
/// The caller retains the owning control, immutable inputs and original deadline.
/// # Examples
/// ```text
/// let results = verifier.review_task_shadow(&saved_task, &claim, &prepared).await;
/// // Retain both reports. Normal finalization uses only the fresh verdict.
/// ```
pub async fn review_task_shadow<T: codetether_application_registry::Application>(
    verifier: &dyn VerifierAgent,
    worker_model: Option<&str>,
    workspace: &Path,
    task: &Task,
    evidence: &str,
    prepared: &PreparedReview,
) -> ShadowReview {
    codetether_goal_verification::incremental::review_task_shadow::<crate::verification::Runtime<T>>(
        verifier, worker_model, workspace, task, evidence, prepared).await
}
