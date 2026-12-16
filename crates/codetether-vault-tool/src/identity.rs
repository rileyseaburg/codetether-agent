//! SPIFFE identity status reporting.
use anyhow::Result;
use codetether_secrets::SecretsManager;
use codetether_tool_core::ToolResult;
use serde_json::json;

pub(crate) fn status(manager: &SecretsManager) -> Result<ToolResult> {
    let report = manager.spiffe_sync_report();
    Ok(ToolResult::success("Vault is connected with a SPIFFE identity")
        .with_metadata("authentication", json!("spiffe"))
        .with_metadata("spiffe", json!(report)))
}
