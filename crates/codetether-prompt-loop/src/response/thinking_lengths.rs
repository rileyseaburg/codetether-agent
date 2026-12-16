//! Keep length recovery scoped to the provider and model that ran out of space.
use crate::LoopState;
use codetether_provider_core::FinishReason;

impl LoopState {
    /// Count consecutive hidden-only length stops for the active request target.
    ///
    /// # Arguments
    /// `provider` and `model` identify the next request after any failover.
    ///
    /// # Returns
    /// Zero for a fresh turn, a different target, or a response that made progress.
    ///
    /// # Examples
    /// ```
    /// let state = codetether_prompt_loop::LoopState::new(None);
    /// assert_eq!(state.thinking_length_retries("zai", "glm-5.4"), 0);
    /// ```
    pub fn thinking_length_retries(&self, provider: &str, model: &str) -> u8 {
        match &self.thinking_lengths {
            Some((p, m, count)) if p == provider && m == model => *count,
            _ => 0,
        }
    }

    pub(super) fn record_thinking_length(
        &mut self,
        provider: &str,
        model: &str,
        reason: FinishReason,
    ) {
        self.thinking_lengths = (reason == FinishReason::Length).then(|| {
            let next = self
                .thinking_length_retries(provider, model)
                .saturating_add(1);
            (provider.to_owned(), model.to_owned(), next)
        });
    }
}
