//! Execute reads concurrently and checkpoint each completed result.
use super::{Host, job::Job, single::run_one};
use codetether_session_events::SessionEvent;
use codetether_stream_bounds as event_payload;
use codetether_tool_execution::Host as ExecutionHost;
use futures::{StreamExt, stream::FuturesUnordered};
use tokio::sync::mpsc;

pub(super) async fn execute<S: Send + 'static>(
    jobs: Vec<Job>,
    registry: &impl ExecutionHost,
    session: &mut impl Host,
    event_tx: &mpsc::Sender<SessionEvent<S>>,
    no_match_count: &mut u32,
) -> anyhow::Result<()> {
    for job in &jobs {
        let args = serde_json::to_string(&job.tool_input).unwrap_or_default();
        let _ = event_tx
            .send(SessionEvent::ToolCallStart {
                tool_call_id: job.tool_id.clone(),
                name: job.tool_name.clone(),
                arguments: event_payload::bounded_tool_arguments(&args),
            })
            .await;
    }
    let session_id = session.id().to_owned();
    let mut pending: FuturesUnordered<_> = jobs
        .into_iter()
        .map(|job| run_one(job, registry, &session_id, event_tx))
        .collect();
    while let Some(output) = pending.next().await {
        super::record_output::append(session, output, no_match_count);
        session.save().await?;
    }
    Ok(())
}
