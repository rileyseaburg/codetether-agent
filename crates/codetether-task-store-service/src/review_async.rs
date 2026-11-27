//! Async ownership of a confined reviewer, separate from the legacy adapter.
use crate::review::CommandReviewer;
use anyhow::{Context, Result, ensure};
use codetether_goal_core::Task;
use codetether_review_coordinator::Outcome;

impl CommandReviewer {
    /// Run the independent helper with bounded I/O and cancellation ownership.
    ///
    /// # Arguments
    /// `task` is the stored requirement; `evidence` is the worker's claim.
    /// Executable and workspace come only from this administrator configuration.
    /// # Returns
    /// The helper's independent decision and resolved verifier identity.
    /// # Errors
    /// Rejects oversized input/output, invalid replies, helper unavailability,
    /// process failures and the unchanged 120-second outer deadline.
    /// Dropping the future kills the local wrapper; it cannot retract requests
    /// already accepted by an external provider.
    /// # Examples
    /// ```text
    /// let outcome = reviewer.verify_async(&stored_task, &worker_evidence).await?;
    /// // Only the owner may persist this result after revision/input checks.
    /// ```
    pub async fn verify_async(&self, task: &Task, evidence: &str) -> Result<Outcome> {
        self.verify_bound(task, evidence, None, None).await
    }

    pub(super) async fn verify_snapshot(
        &self,
        task: &Task,
        evidence: &str,
        snapshot: &std::path::Path,
        execution: &str,
    ) -> Result<Outcome> {
        self.verify_bound(task, evidence, Some(snapshot), Some(execution))
            .await
    }

    async fn verify_bound(
        &self,
        task: &Task,
        evidence: &str,
        snapshot: Option<&std::path::Path>,
        execution: Option<&str>,
    ) -> Result<Outcome> {
        let input = serde_json::to_vec(&serde_json::json!({
            "task": task, "evidence": evidence,
        }))?;
        ensure!(input.len() <= 1_048_576, "TASK_VERIFIER_INPUT_TOO_LARGE");
        let output = tokio::time::timeout(
            std::time::Duration::from_secs(120),
            crate::review_async_process::run(self, &input, snapshot, execution),
        )
        .await
        .context("TASK_VERIFIER_UNAVAILABLE: deadline; outcome_unknown")??;
        crate::review_reply::parse(output)
    }
}
