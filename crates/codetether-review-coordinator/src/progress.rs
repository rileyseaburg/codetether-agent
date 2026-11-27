//! Best-effort bounded telemetry; durable review state is always authoritative.
use crate::Coordinator;
use codetether_goal_core::review::ReviewRecord;
use codetether_review_progress::{Id, ProgressEvent, ReviewStage as S, Update};
use tokio::sync::broadcast;
impl Coordinator {
    /// Subscribe to redacted events; lagged consumers must query durable status.
    /// # Examples
    /// ```no_run
    /// # fn example(owner: &codetether_review_coordinator::Coordinator) {
    /// let mut events = owner.subscribe();
    /// assert!(matches!(events.try_recv(), Err(tokio::sync::broadcast::error::TryRecvError::Empty)));
    /// # }
    /// ```
    pub fn subscribe(&self) -> broadcast::Receiver<ProgressEvent> {
        self.0.progress.subscribe()
    }
    pub(crate) async fn begin_progress(&self, record: &ReviewRecord) {
        let mut driver = self.0.heartbeat.lock().await;
        if driver.is_none() {
            *driver = self
                .0
                .progress
                .start_heartbeats(std::time::Duration::from_secs(5))
                .ok();
        }
        if let (Ok(review), Ok(task)) = (Id::new(&record.id), Id::new(&record.request.task_id)) {
            let _ = self.0.progress.admit(review, task);
            self.stage(record, S::Queued);
        }
    }
    pub(crate) fn stage(&self, record: &ReviewRecord, stage: S) {
        if let Ok(id) = Id::new(&record.id) {
            let counts = self
                .0
                .progress
                .latest(&id)
                .map(|event| event.counts)
                .unwrap_or_default();
            let _ = self.0.progress.publish(
                &id,
                Update {
                    stage,
                    tool: None,
                    counts,
                },
            );
        }
    }
    pub(crate) fn finish_progress(&self, record: &ReviewRecord) {
        use codetether_goal_core::review::ReviewStatus as R;
        let stage = match record.status {
            R::Passed => S::Passed,
            R::Failed => S::Failed,
            R::Unavailable => S::Unavailable,
            R::Cancelled => S::Cancelled,
            R::Stale => S::Stale,
            R::Queued | R::Running | R::Finalizing => return,
        };
        self.stage(record, stage);
        if let Ok(id) = Id::new(&record.id) {
            // The caller already observed the durable terminal record. Subscribers
            // recover missed terminal events through status, not this transient hub.
            self.retire_progress(&id);
        }
    }
}
