//! Observe a submission revision without admitting work or extending a lease.
use crate::ReviewOwner;
use anyhow::{Result, ensure};
use codetether_goal_core::{TaskState, review::task_revision};
use codetether_session_task::ReviewSubmission;

impl ReviewOwner {
    /// Prepare a trusted tool submission from this owner's current journal.
    ///
    /// # Arguments
    /// `task_id` identifies the saved task. `request_id` is generated and retained
    /// by the embedding for this invocation, never taken from model arguments.
    /// # Returns
    /// A descriptor for `codetether_session_task::with_review_submission`.
    /// A known request retains its original revision even after task completion;
    /// the coordinator still checks the entire payload for an exact retry.
    /// # Errors
    /// Rejects changed execution/routing, cancellation, malformed history,
    /// unknown tasks, conflicting request identities or invalid revisions.
    /// # Examples
    /// ```text
    /// let submission = owner.submission("task-1", retained_request_id).await?;
    /// let result = owner.scope(with_review_submission(
    ///     Some(submission), negotiated_tool.execute(arguments),
    /// )).await?;
    /// ```
    pub async fn submission(
        &self, task_id: &str, request_id: String,
    ) -> Result<ReviewSubmission> {
        let log = self.authorize()?;
        let state = TaskState::from_log(&log.read_all().await?);
        self.authorize()?;
        ensure!(state.review_errors.is_empty(), "REVIEW_INVALID_JOURNAL");
        let session = &self.binding.session;
        let original = state.reviews.values().find(|record| {
            record.request.session_id == *session
                && record.request.request_id == request_id
        });
        let revision = if let Some(record) = original {
            ensure!(record.request.task_id == task_id, "REVIEW_IDEMPOTENCY_CONFLICT");
            record.request.expected_revision
        } else {
            ensure!(state.tasks.contains_key(task_id), "REVIEW_TASK_NOT_FOUND");
            task_revision(&state, task_id)
        };
        ReviewSubmission::new(
            session.clone(), task_id.to_owned(), request_id, revision,
        )
    }
}