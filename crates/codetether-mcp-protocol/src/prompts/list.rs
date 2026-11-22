use super::McpPrompt;
use serde::{Deserialize, Serialize};

/// Paginated prompt-list response.
/// # Examples
/// ```
/// let page = codetether_mcp_protocol::ListPromptsResult { prompts: vec![], next_cursor: None };
/// assert!(page.prompts.is_empty());
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListPromptsResult {
    /// Templates on this page.
    pub prompts: Vec<McpPrompt>,
    /// Optional continuation cursor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
}
