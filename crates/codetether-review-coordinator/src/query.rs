//! Durable status and cancellation do not invoke a provider.
use crate::{Coordinator, storage};
use anyhow::Result;
use codetether_goal_core::{
    TaskLog,
    review::{ReviewRecord, ReviewStatus as S},
};
impl Coordinator {
    /// Read an owner-authorized review without starting or reserving execution.
    /// # Arguments
    /// `log` selects the authorized namespace; `id` is its review identity.
    /// # Returns
    /// The current durable review, even after a subscriber disconnected.
    /// # Errors
    /// Returns unknown-review or corrupt-journal errors.
    /// # Examples
    /// ```no_run
    /// # async fn example(c: codetether_review_coordinator::Coordinator,
    /// # l: codetether_goal_core::TaskLog) -> anyhow::Result<()> {
    /// let record = c.status(&l, "review-id").await?;
    /// assert_eq!(record.id, "review-id");
    /// # Ok(()) }
    /// ```
    pub async fn status(&self, log: &TaskLog, id: &str) -> Result<ReviewRecord> {
        let id = id.to_owned();
        storage::edit(log, move |state| {
            Ok((
                state
                    .reviews
                    .get(&id)
                    .cloned()
                    .ok_or_else(|| anyhow::anyhow!("REVIEW_NOT_FOUND"))?,
                None,
            ))
        })
        .await
    }
    /// Fence cancellation atomically, then stop in-process work. This does not
    /// assert cancellation of an already accepted remote provider request.
    /// # Arguments
    /// `log` and `id` must already be authorized by the caller's adapter.
    /// # Returns
    /// The cancelled record, or an existing immutable terminal result.
    /// # Errors
    /// Returns journal or unknown-review errors.
    /// # Examples
    /// ```no_run
    /// # async fn example(c: codetether_review_coordinator::Coordinator,
    /// # l: codetether_goal_core::TaskLog) -> anyhow::Result<()> {
    /// let record = c.cancel(&l, "review-id").await?;
    /// assert!(!record.status.is_active());
    /// # Ok(()) }
    /// ```
    pub async fn cancel(&self, log: &TaskLog, id: &str) -> Result<ReviewRecord> {
        let id = id.to_owned();
        let key = (log.path().to_path_buf(), id.clone());
        let record = storage::edit(log, move |state| {
            let old = state
                .reviews
                .get(&id)
                .ok_or_else(|| anyhow::anyhow!("REVIEW_NOT_FOUND"))?;
            if !old.status.is_active() {
                return Ok((old.clone(), None));
            }
            let next = codetether_goal_core::review::transition(
                state,
                &id,
                old.lease_generation,
                S::Cancelled,
                None,
                Some("cancelled by owner; remote outcome may be unknown".into()),
                None,
                storage::now(),
            )?;
            Ok((next.clone(), Some(next)))
        })
        .await?;
        if record.status == S::Cancelled
            && let Some(cancel) = self.0.active.lock().await.get(&key)
        {
            let _ = cancel.send(true);
        }
        Ok(record)
    }
}
