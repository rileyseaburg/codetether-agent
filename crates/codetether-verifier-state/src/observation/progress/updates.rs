//! Finite inputs only: no method accepts evidence, names, commands or output.
use super::{ProgressReporter, ReviewStage, ToolKind};
impl ProgressReporter {
    /// Signal liveness without resetting the stage clock or tool counters.
    pub fn heartbeat(&self) {
        self.advance(None, None);
    }
    /// Record a stage; terminal stages fence subsequent metadata updates.
    /// # Arguments
    /// * stage - Finite execution stage, not a durable task transition.
    /// # Returns
    /// Nothing; updates for older executions are not projected globally.
    /// # Examples
    /// ```
    /// use codetether_verifier_state::observation::{ObservationStore, ReviewStage};
    /// let ticket = std::sync::Arc::new(ObservationStore::default()).start();
    /// ticket.progress().stage(ReviewStage::ReviewStarted);
    /// ```
    pub fn stage(&self, stage: ReviewStage) {
        self.advance(Some(stage), None);
    }
    /// Increment the observed tool-start counter, using only a coarse category.
    pub fn tool_started(&self, tool: ToolKind) {
        self.advance(Some(ReviewStage::ToolStarted), Some(tool));
    }
    /// Increment the observed tool-return counter without retaining tool results.
    pub fn tool_finished(&self, tool: ToolKind) {
        self.advance(Some(ReviewStage::ToolFinished), Some(tool));
    }
}
