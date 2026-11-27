//! Optional owner-local observations alongside authoritative journal queries.
use crate::Coordinator;
use codetether_goal_core::review::ReviewRecord;
use codetether_review_progress::{Id, ProgressEvent, Timings};

impl Coordinator {
    /// Observe a currently retained execution without changing its authority.
    /// # Arguments
    /// `record` must come from the caller's freshly authenticated journal query.
    /// # Returns
    /// Redacted progress and nearby timing totals, or `None` after release or
    /// restart. Neither telemetry field can grant or imply task completion.
    /// # Examples
    /// Use this only to decorate a durable `review::project` result; never
    /// substitute the progress stage for that result's `completion` field.
    pub fn observe(&self, record: &ReviewRecord) -> Option<(ProgressEvent, Timings)> {
        if !record.status.is_active() {
            return None;
        }
        let id = Id::new(&record.id).ok()?;
        let event = self.0.progress.latest(&id)?;
        (event.task_id.as_str() == record.request.task_id)
            .then(|| self.0.progress.timings(&id).map(|timings| (event, timings)))?
    }
}
