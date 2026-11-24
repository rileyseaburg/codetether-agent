//! Claim a task and update its shared progress timeline.
use super::*;
/// Submit a task claim, returning its attribution when accepted.
///
/// # Arguments
/// * `client` - HTTP client.
/// * `server` - Control-plane URL.
/// * `token` - Optional bearer token.
/// * `worker_id` - Claiming worker identifier.
/// * `agent_name` - Principal used for proof signing.
/// * `task_id` - Task being claimed.
/// * `timeline` - Progress timeline updated at request, rejection and acceptance.
/// # Returns
/// Claim data on success, or `None` for rejection or confirmed pre-start cancellation.
/// # Errors
/// Returns signing, transport, decoding, or cancellation reconciliation errors.
/// # Examples
/// ```rust,no_run
/// # async fn example() -> anyhow::Result<()> {
/// use codetether_a2a_http::worker::claim::claim_task;
/// let mut timeline = codetether_a2a_worker_core::task_timeline::TaskTimeline::new("task", 60);
/// let claimed = claim_task(&reqwest::Client::new(), "http://localhost:8001", &None, "worker", "agent", "task", &mut timeline).await?;
/// # Ok(()) }
/// ```
pub async fn claim_task(
    client: &reqwest::Client,
    server: &str,
    token: &Option<String>,
    worker_id: &str,
    agent_name: &str,
    task_id: &str,
    timeline: &mut task_timeline::TaskTimeline,
) -> Result<Option<ClaimedTaskData>> {
    timeline.checkpoint(task_timeline::TaskCheckpoint::ClaimRequested);
    let request =
        super::super::build_claim_request(client, server, token, worker_id, agent_name, task_id)?;
    let response = request
        .json(&serde_json::json!({ "task_id": task_id }))
        .send()
        .await?;
    if !response.status().is_success() {
        return super::rejected::reject(task_id, response, timeline).await;
    }
    let claim = response.json::<TaskClaimResponse>().await?;
    anyhow::ensure!(
        claim.task_id == task_id && claim.worker_id == worker_id,
        "Claim identity mismatch"
    );
    if let Some(timeout) = claim.task_timeout_seconds.map(|v| v.clamp(60, 604800)) {
        timeline.update_timeout_secs(timeout);
    }
    timeline.set_run_generation(claim.run_id.clone(), claim.resume_attempt);
    if super::cancellation::before_start(client, server, token, worker_id, task_id, timeline)
        .await?
    {
        return Ok(None);
    }
    Ok(Some(super::accepted::record(claim, task_id, timeline)))
}
