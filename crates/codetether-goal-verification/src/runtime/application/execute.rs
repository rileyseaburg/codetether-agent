//! Preserve verifier request fields when invoking the shared agent loop.
use crate::runtime::Run;
use codetether_application_registry::{Application, ToolRegistry};
use codetether_swarm_core::agent_retry::AgentLoopExit;

pub(super) async fn run<
    T: Application,
    A: codetether_swarm_agent::Host<Registry = ToolRegistry<T>>,
>(
    request: Run<'_, ToolRegistry<T>>,
) -> anyhow::Result<(String, usize, usize, AgentLoopExit)> {
    let (events, receiver) = tokio::sync::mpsc::channel(64);
    let progress = request.progress;
    let work = codetether_swarm_agent::run_agent_loop::<A>(
        request.provider,
        request.model,
        request.system,
        request.user,
        request.definitions,
        request.tools,
        request.max_steps,
        request.timeout_secs,
        Some(events),
        request.id,
        None,
        Some(request.workspace),
    );
    super::progress_bridge::run(progress, receiver, work).await
}
