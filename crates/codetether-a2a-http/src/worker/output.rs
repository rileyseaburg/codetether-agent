//! Signed transport for output from a specific claimed execution.
pub use super::output_target::Target;
use anyhow::{Result, ensure};
/// Send plain-text output and require a durable cursor receipt.
/// # Arguments
/// * `target` - Immutable claim identity and destination.
/// * `output` - Human-readable text.
/// # Returns
/// The committed output cursor.
/// # Errors
/// Returns identity, signing, transport, rejection or malformed-receipt errors.
/// # Examples
/// ```no_run
/// # async fn example(target: codetether_a2a_http::worker::output::Target) -> anyhow::Result<()> {
/// let cursor = codetether_a2a_http::worker::output::send(&target, "done".into()).await?;
/// assert!(cursor > 0);
/// # Ok(()) }
/// ```
pub async fn send(target: &Target, output: String) -> Result<u64> {
    send_with_event(target, output, None).await
}
/// Send text and an optional structured event under the same claimed run.
/// # Arguments
/// * `target` - Immutable claim identity and destination.
/// * `output` - Human-readable text.
/// * `event` - Optional structured session event object.
/// # Returns
/// The committed output cursor; uncertain failures are never retried here.
/// # Errors
/// Returns identity, signing, transport, rejection or malformed-receipt errors.
/// # Examples
/// ```no_run
/// # async fn example(target: codetether_a2a_http::worker::output::Target) -> anyhow::Result<()> {
/// codetether_a2a_http::worker::output::send_with_event(&target, "done".into(), None).await?;
/// # Ok(()) }
/// ```
pub async fn send_with_event(
    target: &Target,
    output: String,
    event: Option<serde_json::Value>,
) -> Result<u64> {
    let response = super::output_request::build(target, output, event)?
        .send()
        .await?
        .error_for_status()?;
    let receipt: serde_json::Value = response.json().await?;
    ensure!(
        receipt["success"] == true,
        "output receipt did not confirm success"
    );
    let cursor = receipt["cursor"].as_u64().filter(|v| *v > 0);
    cursor.ok_or_else(|| anyhow::anyhow!("output receipt missing durable cursor"))
}
