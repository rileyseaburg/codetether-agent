//! Keep a claim's run and resume generation together.
use super::TaskTimeline;

impl TaskTimeline {
    /// Retain the server-issued claim identity without inventing legacy generations.
    ///
    /// # Arguments
    /// * `run_id` - Claimed run, or absent for a legacy server.
    /// * `resume_attempt` - Claimed generation, retained only with a run.
    /// # Examples
    /// ```
    /// use codetether_a2a_worker_core::task_timeline::TaskTimeline;
    /// let mut timeline = TaskTimeline::new("task", 60);
    /// timeline.set_run_generation(Some("run".into()), Some(2));
    /// assert_eq!(timeline.resume_attempt(), Some(2));
    /// ```
    pub fn set_run_generation(&mut self, run_id: Option<String>, resume_attempt: Option<u32>) {
        self.set_run_id(run_id);
        self.resume_attempt = self.run_id.as_ref().and(resume_attempt);
    }

    /// Return the generation supplied by the claim, if known.
    ///
    /// # Returns
    /// `None` before a claim or when a legacy claim omits its generation.
    /// # Examples
    /// ```
    /// use codetether_a2a_worker_core::task_timeline::TaskTimeline;
    /// assert_eq!(TaskTimeline::new("task", 60).resume_attempt(), None);
    /// ```
    pub fn resume_attempt(&self) -> Option<u32> {
        self.resume_attempt
    }
}
