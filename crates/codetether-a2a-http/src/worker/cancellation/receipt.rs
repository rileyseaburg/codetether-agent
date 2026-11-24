//! Check bounded cancellation receipts before reporting acknowledgment success.
use super::Request;
pub(super) async fn confirm(
    mut response: reqwest::Response,
    request: &Request,
) -> anyhow::Result<()> {
    let mut bytes = Vec::new();
    while let Some(chunk) = response.chunk().await? {
        anyhow::ensure!(
            bytes.len().saturating_add(chunk.len()) <= 16 * 1024,
            "Cancellation receipt too large"
        );
        bytes.extend_from_slice(&chunk);
    }
    let receipt: serde_json::Value = serde_json::from_slice(&bytes)
        .map_err(|_| anyhow::anyhow!("Invalid cancellation receipt JSON"))?;
    anyhow::ensure!(
        receipt.get("task_id").and_then(serde_json::Value::as_str) == Some(request.task())
            && receipt.get("run_id").and_then(serde_json::Value::as_str) == Some(request.run())
            && receipt.get("status").and_then(serde_json::Value::as_str) == Some("cancelled"),
        "Cancellation receipt does not confirm the requested execution"
    );
    Ok(())
}
