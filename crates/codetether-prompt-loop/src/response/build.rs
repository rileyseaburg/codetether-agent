//! Build-mode evidence requirements for the current human request.
use super::{BuildContext, BuildEvidence};
use crate::LoopState;
use codetether_prompt_policy::loop_constants as limits;
use codetether_repeat_guard::StepEvidence;

impl LoopState {
    /// Capture the original request before tools execute. New human input
    /// resets recovery without treating a synthetic nudge as a new task.
    pub fn prepare_step(&mut self, before: StepEvidence, context: BuildContext<'_>) {
        if self.human_epoch != before.human {
            self.human_epoch = before.human;
            self.stagnant_steps = 0;
            self.shorter_requested = false;
            self.thinking_only_turns = 0;
            self.thinking_lengths = None;
            self.build_retries = 0;
            self.native_retries = 0;
            self.build = None;
        }
        self.build
            .get_or_insert_with(|| BuildEvidence::capture(&context));
    }

    /// Request another attempt when the original task still lacks evidence.
    pub fn tool_first(&mut self, context: BuildContext<'_>, _text: &str, calls: bool) -> bool {
        let build = self
            .build
            .get_or_insert_with(|| BuildEvidence::capture(&context));
        if calls
            || !build.missing()
            || self.build_retries >= limits::BUILD_MODE_TOOL_FIRST_MAX_RETRIES
        {
            return false;
        }
        self.build_retries += 1;
        true
    }
}

#[cfg(test)]
#[path = "build_tests.rs"]
mod tests;
