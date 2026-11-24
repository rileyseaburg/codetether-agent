//! Cancel claimed generations before any executor or child process is started.
use crate::worker::{cancellation, completion::ReleaseTarget};
use codetether_a2a_worker_core::task_timeline::TaskTimeline;
use std::time::Duration;
pub(super) async fn before_start(
    client: &reqwest::Client,
    server: &str,
    token: &Option<String>,
    worker_id: &str,
    task_id: &str,
    timeline: &TaskTimeline,
) -> anyhow::Result<bool> {
    let (Some(run), Some(attempt)) = (timeline.run_id(), timeline.resume_attempt()) else {
        return Ok(false);
    };
    let target = || ReleaseTarget {
        client,
        server,
        token,
        worker_id,
    };
    let request = tokio::time::timeout(
        Duration::from_secs(10),
        cancellation::discover(target(), task_id, run, attempt),
    )
    .await
    .map_err(|_| anyhow::anyhow!("Pre-start cancellation discovery timed out"))??;
    let Some(request) = request else {
        return Ok(false);
    };
    timeline
        .output_delivery()
        .drain(Duration::from_secs(30))
        .await?;
    cancellation::acknowledge(target(), &request).await?;
    Ok(true)
}
