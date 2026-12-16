//! Bridge one read-only group into the shared parallel executor.

use super::super::Runner;
use super::ToolCall;

pub(super) async fn run(runner: &mut Runner<'_>, calls: &[ToolCall]) -> anyhow::Result<bool> {
    let Some(events) = &runner.inner.events else {
        return Ok(false);
    };
    let executed = super::super::super::tool_parallel::try_execute(
        runner.inner.session,
        calls,
        &runner.inner.model.registry,
        &runner.inner.workspace.cwd,
        &runner.inner.model.model_id,
        runner.inner.model.provider.clone(),
        events,
        &mut runner.inner.progress.codesearch_misses,
    )
    .await?;
    if executed {
        runner.inner.progress.tools_executed += calls.len();
    }
    Ok(executed)
}
