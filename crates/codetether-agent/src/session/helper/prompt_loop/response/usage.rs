//! Native adapter for ordered completion usage accounting.
mod host;
use super::super::Runner;
use crate::provider::CompletionResponse;
use std::time::Duration;
pub(super) async fn record(
    runner: &mut Runner<'_>,
    response: &CompletionResponse,
    elapsed: Duration,
) -> anyhow::Result<()> {
    if super::super::inference::enabled(runner) {
        runner.inference.resumed();
        tracing::info!(prompt_tokens = response.usage.prompt_tokens,
            cached_tokens = ?response.usage.cache_read_tokens,
            completion_tokens = response.usage.completion_tokens,
            elapsed_ms = elapsed.as_millis(), "Local inference usage");
    }
    codetether_prompt_loop::usage::record(runner, response, elapsed).await
}
