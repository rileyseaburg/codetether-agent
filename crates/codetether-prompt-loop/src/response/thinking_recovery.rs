//! Per-turn recovery for hidden-only responses.
use super::{ThinkingOnlyExhausted, thinking_only_nudge};
use crate::LoopState;
use codetether_provider_core::CompletionResponse;

const MAX_RETRIES: u8 = 2;

impl LoopState {
    /// Return the next recovery instruction, resetting the streak on other output.
    /// # Arguments
    /// Takes the normalized response, active provider and model, and tracked edit count.
    /// # Returns
    /// A corrective instruction for a retry or `None` for ordinary output.
    /// # Errors
    /// Returns [ThinkingOnlyExhausted] on the third consecutive hidden-only turn.
    /// # Examples
    /// ```
    /// # fn example(response: &codetether_provider_core::CompletionResponse) {
    /// let mut state = codetether_prompt_loop::LoopState::new(None);
    /// assert!(state.thinking_recovery(response, "zai", "glm-5.4", 0).is_ok());
    /// # }
    /// ```
    pub fn thinking_recovery(
        &mut self,
        response: &CompletionResponse,
        provider: &str,
        model: &str,
        files_touched: usize,
    ) -> Result<Option<&'static str>, ThinkingOnlyExhausted> {
        let Some(nudge) = thinking_only_nudge(&response.message.content) else {
            self.thinking_only_turns = 0;
            self.thinking_lengths = None;
            return Ok(None);
        };
        self.thinking_only_turns = self.thinking_only_turns.saturating_add(1);
        let turns = self.thinking_only_turns;
        let finish_reason = response.finish_reason;
        let completion_tokens = response.usage.completion_tokens;
        self.log_thinking(response, provider, model, files_touched, MAX_RETRIES);
        if turns > MAX_RETRIES {
            return Err(ThinkingOnlyExhausted {
                provider: provider.into(),
                model: model.into(),
                turns,
                finish_reason,
                completion_tokens,
                max_tokens: self.max_tokens,
                tools_executed: self.tools_executed,
                files_touched,
            });
        }
        self.record_thinking_length(provider, model, finish_reason);
        Ok(Some(super::thinking::instruction(
            nudge,
            turns == MAX_RETRIES,
            finish_reason,
        )))
    }
}
#[cfg(test)]
#[path = "thinking_recovery_tests.rs"]
mod tests;
