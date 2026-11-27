//! Measure admission independently of detached verification and progress sinks.
use crate::{
    Coordinator,
    telemetry::{self, Counter, Measure, Timer},
};
use anyhow::Result;
use codetether_goal_core::{
    TaskLog,
    review::{ReviewRecord, ReviewRequest},
};
impl Coordinator {
    /// Durably admit a review or return the same request's existing result.
    /// # Arguments
    /// `log` selects owner-authorized local storage; `request` has trusted identity.
    /// # Returns
    /// A durable record, not permission to report the task as complete.
    /// # Errors
    /// Refuses invalid or conflicting input, unauthorized storage, full queues
    /// and ownership/control failures. Retry with the original request identity.
    /// # Examples
    /// Submit through the retained owner's `submit(&log, request).await`, then
    /// query the returned identity until a durable terminal result is available.
    pub async fn submit(&self, log: &TaskLog, request: ReviewRequest) -> Result<ReviewRecord> {
        let _timer = Timer::start(Measure::Admission);
        let result = self.admit_request(log, request).await;
        if result.is_err() {
            telemetry::increment(Counter::Rejected);
        }
        result
    }
}
