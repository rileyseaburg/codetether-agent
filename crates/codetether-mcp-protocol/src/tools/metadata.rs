use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Stored tool metadata; absent optional fields serialize as null.
/// # Examples
/// ```
/// use codetether_mcp_protocol::ToolMetadata;
/// let tool = ToolMetadata::new("ping".into(), None, serde_json::json!({}));
/// assert!(tool.endpoint.is_none());
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ToolMetadata {
    /// Tool name.
    pub name: String,
    /// Optional description.
    pub description: Option<String>,
    /// JSON Schema retained under the snake_case key `input_schema`.
    pub input_schema: Value,
    /// Optional HTTP or other endpoint.
    pub endpoint: Option<String>,
    /// Optional application-specific metadata.
    pub metadata: Option<Value>,
    /// Registration timestamp using serde's SystemTime representation.
    pub registered_at: std::time::SystemTime,
}
