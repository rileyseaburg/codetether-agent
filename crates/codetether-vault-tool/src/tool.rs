//! Agent tool contract for SPIFFE-authenticated Vault operations.
use crate::{actions, params, schema};
use anyhow::Result;
use async_trait::async_trait;
use codetether_tool_core::{Tool, ToolResult};
use serde_json::Value;

/// Agent-visible Vault capability backed by the configured workload identity.
///
/// # Examples
/// ```
/// let tool = codetether_vault_tool::VaultTool::new();
/// assert_eq!(codetether_tool_core::Tool::id(&tool), "vault");
/// ```
pub struct VaultTool;

impl Default for VaultTool {
    fn default() -> Self {
        Self::new()
    }
}

impl VaultTool {
    /// Construct a Vault tool without authenticating eagerly.
    pub fn new() -> Self {
        Self
    }
}

#[async_trait]
impl Tool for VaultTool {
    fn id(&self) -> &str {
        "vault"
    }

    fn name(&self) -> &str {
        "Vault"
    }

    fn description(&self) -> &str {
        "SPIFFE-authenticated Vault provider secrets. Actions: status, list, inspect, put. Secret values are redacted and never returned by inspect/list."
    }

    fn parameters(&self) -> Value {
        schema::parameters()
    }

    async fn execute(&self, args: Value) -> Result<ToolResult> {
        actions::execute(params::parse(args)?).await
    }
}
