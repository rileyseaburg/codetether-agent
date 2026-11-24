//! Retain the server-issued run identity for fenced task completion.
use super::TaskTimeline;

impl TaskTimeline {
    /// Retain the run identifier returned by a successful claim.
    ///
    /// # Arguments
    /// * `run_id` - Server-issued run identity, or absent for a legacy claim.
    /// # Examples
    /// ```
    /// use codetether_a2a_worker_core::task_timeline::TaskTimeline;
    /// let mut timeline = TaskTimeline::new("task", 60);
    /// timeline.set_run_id(Some("run-1".into()));
    /// assert_eq!(timeline.run_id(), Some("run-1"));
    /// ```
    pub fn set_run_id(&mut self, run_id: Option<String>) {
        self.run_id = run_id;
        self.resume_attempt = None;
    }

    /// Return the claimed run identity used to fence completion requests.
    ///
    /// # Returns
    /// The server-issued identifier, or `None` before a claim supplies one.
    /// # Examples
    /// ```
    /// use codetether_a2a_worker_core::task_timeline::TaskTimeline;
    /// assert_eq!(TaskTimeline::new("task", 60).run_id(), None);
    /// ```
    pub fn run_id(&self) -> Option<&str> {
        self.run_id.as_deref()
    }
}
