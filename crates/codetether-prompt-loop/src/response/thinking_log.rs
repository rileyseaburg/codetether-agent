//! Metadata-only diagnostics for a hidden response, including the terminal one.
use crate::LoopState;
use codetether_provider_core::CompletionResponse;

impl LoopState {
    pub(super) fn log_thinking(
        &self,
        response: &CompletionResponse,
        provider: &str,
        model: &str,
        files_touched: usize,
        max_retries: u8,
    ) {
        let turns = self.thinking_only_turns;
        tracing::warn!(
            provider,
            model,
            turns,
            max_retries,
            finish_reason = ?response.finish_reason,
            prompt_tokens = response.usage.prompt_tokens,
            completion_tokens = response.usage.completion_tokens,
            total_tokens = response.usage.total_tokens,
            max_tokens = self.max_tokens,
            tools_executed = self.tools_executed,
            files_touched,
            exhausted = turns > max_retries,
            "Assistant returned only reasoning"
        );
    }
}
