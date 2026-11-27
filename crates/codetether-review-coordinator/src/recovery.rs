//! Reconcile durable jobs only after acquiring exclusive execution ownership.
use crate::{Coordinator, storage};
use anyhow::Result;
use codetether_goal_core::{TaskLog, review::ReviewStatus as S};
impl Coordinator {
    /// Resume unclaimed jobs and fence interrupted executions as unavailable.
    /// # Arguments
    /// `log` is a journal authorized by the caller's runtime or service.
    /// # Returns
    /// Number of jobs scheduled or terminally reconciled. Capacity-limited queued
    /// jobs remain durable; call again when capacity becomes available.
    /// # Errors
    /// Refuses remote journals, active foreign owners, and corrupt storage.
    /// # Examples
    /// ```no_run
    /// # async fn example(c: codetether_review_coordinator::Coordinator, log: codetether_goal_core::TaskLog) -> anyhow::Result<()> {
    /// c.recover(&log).await?;
    /// # Ok(()) }
    /// ```
    pub async fn recover(&self, log: &TaskLog) -> Result<usize> {
        self.own(log).await?;
        let _admission = self.0.admission.lock().await;
        let records = storage::edit(log, |state| {
            Ok((
                state
                    .reviews
                    .values()
                    .filter(|r| r.status.is_active())
                    .cloned()
                    .collect::<Vec<_>>(),
                None,
            ))
        })
        .await?;
        let mut count = 0;
        for record in records {
            let key = (log.path().to_path_buf(), record.id.clone());
            if self.0.active.lock().await.contains_key(&key) {
                continue;
            }
            if record.status != S::Queued || record.request.deadline_ms <= storage::now() {
                let reason = if record.status == S::Queued {
                    "deadline exceeded before dispatch"
                } else {
                    "execution owner lost; outcome_unknown; automatic provider retry refused"
                };
                storage::update(
                    log,
                    &record,
                    S::Unavailable,
                    None,
                    Some(reason.into()),
                    None,
                )
                .await?;
                count += 1;
                crate::telemetry::increment(crate::telemetry::Counter::Recovered);
            } else if self.0.limits.workers > 0
                && let Ok(permit) = self.0.queued.clone().try_acquire_owned()
            {
                self.schedule(log, &record, permit).await?;
                count += 1;
            }
        }
        Ok(count)
    }
}
