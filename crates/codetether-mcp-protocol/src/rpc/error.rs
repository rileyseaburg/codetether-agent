use serde::{Deserialize, Serialize};
use serde_json::Value;

/// JSON-RPC error code, message, and optional application-specific data.
///
/// # Examples
///
/// ```
/// use codetether_mcp_protocol::JsonRpcError;
/// let error = JsonRpcError::parse_error("invalid JSON");
/// assert_eq!(error.code, -32700);
/// assert!(error.data.is_none());
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonRpcError {
    /// JSON-RPC or application error code.
    pub code: i32,
    /// Human-readable failure message.
    pub message: String,
    /// Optional additional details, omitted when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub data: Option<Value>,
}
