//! Apply parallel read-only tool outputs to a session.

use tokio::sync::mpsc;

use crate::Host;
use codetether_session_events::SessionEvent;
use codetether_tool_execution::Host as ExecutionHost;

/// Prepare, execute and record a batch containing at least two eligible reads.
/// # Arguments
/// `session` supplies persistence and recording; `calls` is the proposed batch;
/// `registry` supplies execution gates; `event_tx` receives progress events;
/// `no_match_count` tracks consecutive empty code-search results in completion order.
/// # Returns
/// False if the batch is ineligible; true after recording and persisting it.
/// # Errors
/// Propagates checkpoint failures; executed calls must never be retried as a fallback.
/// # Panics
/// Progress registration can panic if its shared registry lock was poisoned.
/// # Examples
/// ```no_run
/// # async fn example(session: &mut impl codetether_tool_parallel::Host,
/// # execution: &impl codetether_tool_execution::Host,
/// # tx: &tokio::sync::mpsc::Sender<codetether_session_events::SessionEvent<()>>) {
/// let mut misses = 0;
/// assert!(!codetether_tool_parallel::try_execute(
///     session, &[], execution, tx, &mut misses
/// ).await.unwrap());
/// # }
/// ```
pub async fn try_execute<S: Send + 'static>(
    session: &mut impl Host,
    calls: &[(String, String, serde_json::Value)],
    registry: &impl ExecutionHost,
    event_tx: &mpsc::Sender<SessionEvent<S>>,
    no_match_count: &mut u32,
) -> anyhow::Result<bool> {
    let Some(jobs) = super::prepare::prepare(calls, session) else {
        return Ok(false);
    };
    session.save().await?;
    tracing::info!(target: "codetether_agent::session::helper::tool_modules::tool_parallel::record",
        count = jobs.len(),
        "Executing read-only tool batch in parallel"
    );
    super::run::execute(jobs, registry, session, event_tx, no_match_count).await?;
    Ok(true)
}
