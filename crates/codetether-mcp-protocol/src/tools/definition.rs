use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Tool definition with a JSON Schema describing its input.
/// # Examples
/// ```
/// use codetether_mcp_protocol::McpTool;
/// let tool = McpTool { name: "ping".into(), description: None, input_schema: serde_json::json!({}) };
/// assert_eq!(tool.name, "ping");
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpTool {
    /// Tool name used for invocation.
    pub name: String,
    /// Optional description omitted when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// JSON Schema, serialized as `inputSchema`.
    pub input_schema: Value,
}
/// Paginated tool-list response.
/// # Examples
/// ```
/// let page = codetether_mcp_protocol::ListToolsResult { tools: vec![], next_cursor: None };
/// assert!(page.tools.is_empty());
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListToolsResult {
    /// Tools on this page.
    pub tools: Vec<McpTool>,
    /// Continuation cursor, omitted when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
}
