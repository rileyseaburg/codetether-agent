//! Fence synchronous completion against concurrent asynchronous review activity.
use super::{ReviewRecord, task_revision};
use crate::{SessionTaskStatus, TaskState};
use anyhow::{Result, ensure};
use std::collections::BTreeMap;

/// Trusted snapshot of one task's revision and complete review projection.
/// This is not a verdict or a capability. Capture before independent review,
/// then check the same journal inside its serialized completion transaction.
/// Unrelated tasks' activity does not invalidate this snapshot.
/// # Examples
/// ```text
/// let fence = LegacyCompletionFence::capture(&state, id, &status)?;
/// // Run independent review without holding the journal lock.
/// // Inside the transaction: fence.as_ref().map(|f| f.check(&latest)).transpose()?;
/// ```
#[derive(Debug, PartialEq, Eq)]
pub struct LegacyCompletionFence {
    task_id: String,
    revision: u64,
    reviews: BTreeMap<String, ReviewRecord>,
}

impl LegacyCompletionFence {
    /// Capture the expected state for a legacy completion, not other updates.
    /// # Arguments
    /// `state` is the current authoritative journal projection; `id` and
    /// `status` identify the requested task transition.
    /// # Returns
    /// A completion fence, or `None` for a non-completion transition.
    /// # Errors
    /// Rejects corrupt review history, absent tasks, saturated revisions and
    /// active target reviews before another independent verifier is started.
    /// # Examples
    /// See the type-level transaction sequence.
    pub fn capture(
        state: &TaskState,
        id: &str,
        status: &SessionTaskStatus,
    ) -> Result<Option<Self>> {
        if *status != SessionTaskStatus::Done {
            return Ok(None);
        }
        ensure!(state.review_errors.is_empty(), "REVIEW_INVALID_JOURNAL");
        ensure!(state.tasks.contains_key(id), "TASK_NOT_FOUND");
        let revision = task_revision(state, id);
        ensure!(revision < u64::MAX, "TASK_REVISION_EXHAUSTED");
        let reviews: BTreeMap<_, _> = state
            .reviews
            .iter()
            .filter(|(_, record)| record.request.task_id == id)
            .map(|(key, record)| (key.clone(), record.clone()))
            .collect();
        if let Some(active) = reviews.values().find(|record| record.status.is_active()) {
            anyhow::bail!("REVIEW_ALREADY_ACTIVE: {}", active.id);
        }
        Ok(Some(Self {
            task_id: id.into(),
            revision,
            reviews,
        }))
    }

    /// Recheck immediately before appending done while holding the journal lock.
    /// # Arguments
    /// `state` must be freshly folded from that same locked journal.
    /// # Returns
    /// Unit only if the target revision and all its review records are unchanged.
    /// # Errors
    /// Returns the capture refusals or `TASK_CHANGED_DURING_REVIEW`. Admission
    /// followed by cancellation/failure still invalidates the old snapshot.
    /// # Examples
    /// Use `fence.check(&latest)?` inside `TaskLog::transaction_blocking`.
    pub fn check(&self, state: &TaskState) -> Result<()> {
        ensure!(
            Self::capture(state, &self.task_id, &SessionTaskStatus::Done)?.as_ref() == Some(self),
            "TASK_CHANGED_DURING_REVIEW"
        );
        Ok(())
    }
}
