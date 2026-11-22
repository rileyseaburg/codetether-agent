use super::ToolContent;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Tool invocation; omitted arguments deserialize as JSON null.
/// # Examples
/// ```
/// let call = codetether_mcp_protocol::CallToolParams { name: "ping".into(), arguments: serde_json::json!({}) };
/// assert_eq!(call.name, "ping");
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CallToolParams {
    /// Tool to invoke.
    pub name: String,
    /// Tool input; serialized even when null.
    #[serde(default)]
    pub arguments: Value,
}
/// Tool reply with explicit `isError` status, defaulting to false on input.
/// # Examples
/// ```
/// let result = codetether_mcp_protocol::CallToolResult { content: vec![], is_error: false };
/// assert!(!result.is_error);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CallToolResult {
    /// Returned content blocks.
    pub content: Vec<ToolContent>,
    /// Tool-level failure flag.
    #[serde(default)]
    pub is_error: bool,
}
