//! Persist admission before scheduling any provider work.
use crate::{Coordinator, storage};
use anyhow::{Result, ensure};
use codetether_goal_core::{
    TaskLog,
    review::{ReviewRecord, ReviewRequest, ReviewStatus, admit},
};
impl Coordinator {
    /// Durably admit a request or return its original idempotent result.
    /// # Arguments
    /// `log` is owner-authorized local storage; `request` has runtime-bound identity.
    /// # Returns
    /// A durable record, not necessarily a completed task.
    /// # Errors
    /// Rejects unauthorized storage, invalid input, conflicts, and full queues.
    /// # Examples
    /// ```no_run
    /// # async fn example(c: codetether_review_coordinator::Coordinator,
    /// # l: codetether_goal_core::TaskLog, r: codetether_goal_core::review::ReviewRequest) -> anyhow::Result<()> {
    /// let record = c.submit(&l, r).await?;
    /// assert!(!record.id.is_empty());
    /// # Ok(()) }
    /// ```
    pub(crate) async fn admit_request(
        &self,
        log: &TaskLog,
        request: ReviewRequest,
    ) -> Result<ReviewRecord> {
        ensure!(
            serde_json::to_vec(&request)?.len() <= 65536,
            "REVIEW_REQUEST_TOO_LARGE"
        );
        let retry = request.clone();
        let existing = storage::edit(log, move |state| {
            let record = admit(state, &retry, storage::now())?;
            Ok((state.reviews.get(&record.id).cloned(), None))
        })
        .await?;
        // A query/retry never needs to take execution ownership from another process.
        if let Some(record) = existing {
            return Ok(crate::telemetry::duplicate(record));
        }
        crate::control::admit(&request.session_id)?;
        self.own(log).await?;
        let _admission = self.0.admission.lock().await;
        let limits = self.0.limits;
        let permit = self.0.queued.clone().try_acquire_owned().ok();
        let capacity = permit.is_some() && limits.workers > 0;
        let record = storage::edit(log, move |state| {
            let record = admit(state, &request, storage::now())?;
            if state.reviews.contains_key(&record.id) {
                return Ok(crate::telemetry::duplicate((record, None)));
            }
            ensure!(
                capacity
                    && state
                        .reviews
                        .values()
                        .filter(|r| r.request.session_id == request.session_id
                            && r.status == ReviewStatus::Queued)
                        .count()
                        < limits.per_session,
                "REVIEW_QUEUE_FULL"
            );
            Ok((record.clone(), Some(record)))
        })
        .await?;
        if record.status == ReviewStatus::Queued
            && let Some(permit) = permit
        {
            self.schedule(log, &record, permit).await?;
        }
        Ok(record)
    }
}
