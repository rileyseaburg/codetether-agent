//! Native adapter for shared truncated-tool-call repair.
use super::super::Runner;
use crate::provider::CompletionResponse;
#[path = "truncation/host.rs"]
mod host;
type ToolCall = (String, String, serde_json::Value);
pub(super) async fn record(
    runner: &mut Runner<'_>,
    response: &CompletionResponse,
    calls: &[ToolCall],
    truncated: &[(String, String)],
) -> bool {
    if !truncated.is_empty() {
        tracing::warn!(
            provider = %runner.inner.model.provider_name,
            model = %runner.inner.model.model_id,
            finish_reason = ?response.finish_reason,
            completion_tokens = response.usage.completion_tokens,
            invalid_calls = truncated.len(),
            valid_calls = calls.len(),
            "Repairing malformed tool calls"
        );
    }
    codetether_prompt_loop::repair::record(
        &mut host::Native {
            session: &mut *runner.inner.session,
            output: &mut runner.inner.progress.output,
            events: runner.inner.events.as_ref(),
        },
        &response.message,
        calls.is_empty(),
        truncated,
    )
    .await
}
