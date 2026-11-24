//! Transport an acknowledgment only after the caller has confirmed termination.
use super::Request;
use crate::worker::{completion::ReleaseTarget, proof};
/// Acknowledge that the requested execution stopped and its output drained.
/// # Arguments
/// `target` supplies the existing worker client, server, credential and identity.
/// `request` must match the execution that the caller has stopped and drained.
/// # Returns
/// Unit after the server confirms the cancellation commit.
/// # Errors
/// Propagates signing or transport failures and rejects non-200 responses or
/// receipts that do not confirm cancellation of this exact task and run.
/// A 409 is not success: reconcile server state before any retry. Error responses
/// are not logged or copied into the error because they may contain secrets.
/// # Examples
/// ```no_run
/// # async fn example(target: codetether_a2a_http::worker::completion::ReleaseTarget<'_>, request: &codetether_a2a_http::worker::cancellation::Request) -> anyhow::Result<()> {
/// // Only after stopping this execution and draining its output:
/// codetether_a2a_http::worker::cancellation::acknowledge(target, request).await?;
/// # Ok(()) }
/// ```
pub async fn acknowledge(target: ReleaseTarget<'_>, request: &Request) -> anyhow::Result<()> {
    let payload = request.payload();
    let resource = proof::mutation_resource(request.task(), &payload)?;
    let builder = target
        .client
        .post(format!(
            "{}/v1/worker/tasks/cancellation-ack",
            target.server.trim_end_matches('/')
        ))
        .timeout(std::time::Duration::from_secs(10))
        .json(&payload);
    let mut builder =
        proof::apply_configured(builder, "cancellation-ack", target.worker_id, &resource)?;
    if let Some(token) = target.token {
        builder = builder.bearer_auth(token);
    }
    let response = builder.send().await?;
    let status = response.status();
    anyhow::ensure!(
        status == reqwest::StatusCode::OK,
        "Cancellation acknowledgment rejected: HTTP {status}"
    );
    super::receipt::confirm(response, request).await
}
