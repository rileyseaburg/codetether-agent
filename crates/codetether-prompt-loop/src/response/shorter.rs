//! Replace clipped prose before it can be published as a final answer.
use crate::LoopState;
use codetether_provider_core::CompletionResponse;

impl LoopState {
    /// Request one concise replacement for a length-limited answer.
    /// # Errors
    /// Returns an error when another answer is clipped before progress.
    /// # Examples
    /// ```
    /// # fn retry(response: &codetether_provider_core::CompletionResponse) {
    /// let mut state = codetether_prompt_loop::LoopState::new(None);
    /// assert!(state.shorter_answer(response).is_ok());
    /// assert!(state.shorter_answer(response).is_err());
    /// # }
    /// ```
    pub fn shorter_answer(
        &mut self,
        response: &CompletionResponse,
    ) -> anyhow::Result<&'static str> {
        tracing::warn!(
            completion_tokens = response.usage.completion_tokens,
            max_tokens = self.max_tokens,
            exhausted = self.shorter_requested,
            "Provider clipped the visible answer"
        );
        anyhow::ensure!(
            !self.shorter_requested,
            "Provider reached the output limit twice without completing its answer. No partial answer was accepted."
        );
        self.shorter_requested = true;
        Ok(
            "Your answer was cut off at the output limit. Give a shorter, self-contained answer or make one complete tool call if work remains.",
        )
    }
}
