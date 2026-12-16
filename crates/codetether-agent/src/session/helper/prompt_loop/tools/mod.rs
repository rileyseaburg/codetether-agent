//! Tool-call batch dispatch for the shared prompt loop.

mod archive;
mod bus;
mod call;
mod call_guard;
mod codesearch;
mod compact;
mod discovery;
mod dispatch;
#[cfg(test)]
mod image_recording_tests;
mod invoke;
mod outcome;
mod parallel;
mod publish;
mod refresh;
mod rlm;
mod simple;

use super::Runner;
use anyhow::Result;
type ToolCall = (String, String, serde_json::Value);

/// Executes a parsed tool-call batch, using parallelism for streaming calls.
///
/// # Errors
///
/// Returns an error when sequential tool dispatch cannot complete.
pub(super) async fn execute(
    runner: &mut Runner<'_>,
    step: usize,
    calls: Vec<ToolCall>,
) -> Result<()> {
    anyhow::ensure!(
        !runner.greeting,
        "Unexpected tool call in a tool-free greeting"
    );
    dispatch::run(runner, step, calls).await
}
