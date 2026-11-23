//! Share output delivery accounting across execution and terminal release.
use super::TaskTimeline;
use crate::output_delivery::Delivery;
use std::sync::Arc;
impl TaskTimeline {
    /// Return this run's output delivery barrier.
    /// # Returns
    /// A shared barrier retained even if execution is cancelled by its timeout.
    /// # Examples
    /// ```
    /// use codetether_a2a_worker_core::task_timeline::TaskTimeline;
    /// let timeline = TaskTimeline::new("task", 60);
    /// assert!(std::sync::Arc::ptr_eq(&timeline.output_delivery(), &timeline.output_delivery()));
    /// ```
    pub fn output_delivery(&self) -> Arc<Delivery> {
        Arc::clone(&self.output_delivery)
    }
}
