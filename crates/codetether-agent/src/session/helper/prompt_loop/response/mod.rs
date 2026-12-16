//! Completion normalization and usage reporting.

mod build_exhaustion;
pub(super) mod build_guard;
mod flow;
mod goal;
#[path = "narration.rs"]
pub mod narration;
mod native_guard;
pub(super) mod nudge;
mod output;
mod terminal;
mod thinking_only;
mod truncation;
mod usage;

use super::Runner;
use crate::provider::CompletionResponse;

pub(super) use flow::handle;

pub(super) async fn continue_goal(
    runner: &mut Runner<'_>,
) -> anyhow::Result<super::state::StepFlow> {
    goal::flow(runner).await
}

pub(super) async fn usage(
    runner: &mut Runner<'_>,
    response: &CompletionResponse,
    elapsed: std::time::Duration,
) -> anyhow::Result<()> {
    usage::record(runner, response, elapsed).await
}

/// Normalizes textual or router-formatted tool calls in a completion.
pub(super) async fn normalize(
    runner: &Runner<'_>,
    response: CompletionResponse,
) -> CompletionResponse {
    if runner.greeting || response.finish_reason == codetether_provider_core::FinishReason::Length {
        // Never reinterpret a clipped prose example as an executable call.
        return response;
    }
    let response = if let Some(router) = &runner.inner.router {
        router
            .maybe_reformat(
                response,
                &runner.inner.model.tools,
                runner.inner.model.supports_tools,
            )
            .await
    } else {
        response
    };
    super::super::markup::normalize_textual_tool_calls(response, &runner.inner.model.tools)
}
