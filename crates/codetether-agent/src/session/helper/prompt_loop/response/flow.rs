//! Routing of one normalized completion response.

use super::super::{Runner, state::StepFlow};
use crate::provider::CompletionResponse;
use anyhow::Result;
#[path = "driver_host/effects.rs"]
mod effects;
#[path = "driver_host/guards.rs"]
mod guards;
#[path = "driver_host/tools.rs"]
mod tools;

/// Applies response guards and dispatches any parsed tool calls.
///
/// # Errors
///
/// Returns an error from validation or tool execution.
pub(in crate::session::helper::prompt_loop) async fn handle(
    runner: &mut Runner<'_>,
    step: usize,
    response: CompletionResponse,
) -> Result<StepFlow> {
    let before = runner.inner.session.metadata.progress.step;
    let inner = &mut runner.inner;
    inner.progress.prepare_step(
        before,
        codetether_prompt_loop::response::BuildContext {
            agent: &inner.session.agent,
            messages: &inner.session.messages,
            tools: &inner.model.tools,
            cwd: &inner.workspace.cwd,
        },
    );
    let flow = codetether_prompt_loop::driver::handle(runner, step, response).await?;
    if !matches!(flow, StepFlow::Finish) {
        let inner = &mut runner.inner;
        inner.progress.record_step(
            before,
            inner.session.metadata.progress.step,
            inner.workspace.touched.len(),
        )?;
    }
    Ok(flow)
}
