use super::PromptMessage;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Request to instantiate a prompt with optional JSON arguments.
/// # Examples
/// ```
/// let params = codetether_mcp_protocol::GetPromptParams { name: "hello".into(), arguments: serde_json::Value::Null };
/// assert_eq!(params.name, "hello");
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetPromptParams {
    /// Template name.
    pub name: String,
    /// Bound arguments; omitted input defaults to null.
    #[serde(default)]
    pub arguments: Value,
}
/// Instantiated prompt messages and optional description.
/// # Examples
/// ```
/// let result = codetether_mcp_protocol::GetPromptResult { description: None, messages: vec![] };
/// assert!(result.messages.is_empty());
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct GetPromptResult {
    /// Optional result description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Ordered messages.
    pub messages: Vec<PromptMessage>,
}
