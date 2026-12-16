//! Bound retries across different response and tool failure modes.
use crate::LoopState;
use codetether_prompt_policy::loop_constants::MAX_STEPS_WITHOUT_PROGRESS;
use codetether_repeat_guard::StepEvidence;

/// The run continued without fresh successful tool results or human direction.
/// # Examples
/// ```
/// let error = codetether_prompt_loop::response::NoProgress { steps: 15, tools: 0, files: 0 };
/// assert!(error.to_string().contains("15 steps"));
/// ```
#[derive(Debug, thiserror::Error)]
#[error(
    "Stopped after {steps} steps without new evidence. Tools executed: {tools}. Tracked files touched: {files}."
)]
pub struct NoProgress {
    /// Unproductive provider steps, excluding waits.
    pub steps: u32,
    /// Total tool invocations in this run.
    pub tools: usize,
    /// Distinct files touched by successful structured edits.
    pub files: usize,
}

impl LoopState {
    /// Account for one continuing step, including early returns from retry guards.
    /// # Errors
    /// Returns [NoProgress] after the shared inactivity budget is exhausted.
    /// # Examples
    /// ```
    /// let mut state = codetether_prompt_loop::LoopState::new(None);
    /// assert!(state.record_step(Default::default(), Default::default(), 0).is_ok());
    /// ```
    pub fn record_step(
        &mut self,
        before: StepEvidence,
        after: StepEvidence,
        files: usize,
    ) -> Result<(), NoProgress> {
        if let Some(build) = &mut self.build {
            build.success |= before.successes != after.successes;
        }
        if before.discoveries != after.discoveries
            || before.human != after.human
            || files > self.tracked_files
        {
            self.stagnant_steps = 0;
            self.shorter_requested = false;
        } else if before.waits == after.waits {
            self.stagnant_steps = self.stagnant_steps.saturating_add(1);
        }
        self.tracked_files = files;
        if self.stagnant_steps >= MAX_STEPS_WITHOUT_PROGRESS {
            return Err(NoProgress {
                steps: self.stagnant_steps,
                tools: self.tools_executed,
                files,
            });
        }
        Ok(())
    }
}
#[cfg(test)]
#[path = "watchdog_tests.rs"]
mod tests;
