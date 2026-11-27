//! Submission identity retained by the trusted client across unknown outcomes.
use anyhow::{Result, ensure};

/// Runtime-owned retry identity and observed task revision, not model arguments.
///
/// Keep the same value when delivery times out or acknowledgment is lost.
/// A fresh identity represents a new attempt and requires explicit runtime
/// policy; neither this value nor a retry extends the owner's deadline.
/// # Examples
/// ```text
/// let submission = ReviewSubmission::new(session_id, task_id, request_id, revision)?;
/// with_review_submission(Some(submission), tool.execute(arguments)).await;
/// ```
#[derive(Clone)]
pub struct ReviewSubmission {
    pub(crate) session_id: String,
    pub(crate) task_id: String,
    pub(crate) request_id: String,
    pub(crate) revision: u64,
}

impl ReviewSubmission {
    /// Bind one runtime-selected request identity to an observed task revision.
    /// # Arguments
    /// All identities must originate from the authenticated embedding. The
    /// revision is observed from the saved task, not a guessed counter.
    /// # Returns
    /// A clonable descriptor for [`crate::with_review_submission`].
    /// # Errors
    /// Rejects blank or oversized identities and zero/saturated revisions.
    /// # Examples
    /// See [`ReviewSubmission`] for the invocation pattern.
    pub fn new(
        session_id: String,
        task_id: String,
        request_id: String,
        revision: u64,
    ) -> Result<Self> {
        ensure!(
            [&session_id, &task_id, &request_id]
                .into_iter()
                .all(|id| !id.trim().is_empty() && id.len() <= 4096),
            "REVIEW_SUBMISSION_IDENTITY_INVALID"
        );
        ensure!(
            revision > 0 && revision < u64::MAX,
            "REVIEW_SUBMISSION_REVISION_INVALID"
        );
        Ok(Self {
            session_id,
            task_id,
            request_id,
            revision,
        })
    }
}
