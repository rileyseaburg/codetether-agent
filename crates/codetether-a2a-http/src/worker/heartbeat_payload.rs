//! Build the existing extended task heartbeat payload.
use anyhow::{Context, Result};
/// Prepare the task ID and payload before signing a heartbeat request.
///
/// # Arguments
/// * `worker_id` - Registered worker identity asserted in the payload.
/// * `progress` - Snapshot containing task ID, run ID and checkpoint sequence.
/// * `lease_seconds` - Requested lease extension.
/// # Returns
/// The task identifier and request body for signing and delivery.
/// # Examples
/// ```
/// use codetether_a2a_http::worker::prepare_extended_heartbeat;
/// let (_, body) = prepare_extended_heartbeat("worker", serde_json::json!({
///     "task_id": "task", "run_id": "run", "checkpoint_seq": 1
/// }), 600).unwrap();
/// assert_eq!(body["run_id"], "run");
/// ```
/// # Errors
/// Returns an error when progress lacks task/run identity or a valid checkpoint sequence.
pub fn prepare_extended_heartbeat(
    worker_id: &str,
    progress: serde_json::Value,
    lease_seconds: u64,
) -> Result<(String, serde_json::Value)> {
    let task_id = progress
        .get("task_id")
        .and_then(|value| value.as_str())
        .filter(|value| !value.is_empty())
        .context("active task progress missing task_id")?
        .to_string();
    let run_id = progress
        .get("run_id")
        .and_then(|value| value.as_str())
        .filter(|value| !value.is_empty())
        .context("active task progress missing run_id")?
        .to_string();
    let checkpoint_seq = progress
        .get("checkpoint_seq")
        .and_then(|value| value.as_u64())
        .filter(|value| (1..=i32::MAX as u64).contains(value))
        .context("active task progress missing valid checkpoint_seq")?;
    let status_message = progress
        .get("current_checkpoint")
        .and_then(|value| value.as_str())
        .map(ToString::to_string);
    let payload = serde_json::json!({ "task_id": &task_id, "run_id": run_id, "worker_id": worker_id, "status_message": status_message, "checkpoint": progress, "checkpoint_seq": checkpoint_seq, "lease_extension_seconds": lease_seconds });

    Ok((task_id, payload))
}
