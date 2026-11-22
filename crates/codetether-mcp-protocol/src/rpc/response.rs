use super::{JsonRpcError, RequestId};
use crate::JSONRPC_VERSION;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// JSON-RPC response; deserialization deliberately permits either payload field.
///
/// # Examples
/// ```
/// use codetether_mcp_protocol::{JsonRpcResponse, RequestId};
/// let response = JsonRpcResponse::success(RequestId::Number(1), serde_json::json!(true));
/// assert!(response.error.is_none());
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonRpcResponse {
    /// JSON-RPC version, set to `"2.0"` by constructors.
    pub jsonrpc: String,
    /// Identifier of the request being answered.
    pub id: RequestId,
    /// Optional successful result, omitted when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub result: Option<Value>,
    /// Optional error payload, omitted when absent.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub error: Option<JsonRpcError>,
}
impl JsonRpcResponse {
    /// Construct a successful response.
    ///
    /// # Arguments
    /// * `id` — Request identifier.
    /// * `result` — Result value, including explicit JSON null.
    /// # Returns
    /// A JSON-RPC 2.0 response with no error.
    /// # Examples
    /// ```
    /// use codetether_mcp_protocol::{JsonRpcResponse, RequestId};
    /// assert!(JsonRpcResponse::success(RequestId::Number(1), serde_json::Value::Null).result.is_some());
    /// ```
    pub fn success(id: RequestId, result: Value) -> Self {
        Self {
            jsonrpc: JSONRPC_VERSION.to_string(),
            id,
            result: Some(result),
            error: None,
        }
    }
    /// Construct an error response.
    ///
    /// # Arguments
    /// * `id` — Request identifier.
    /// * `error` — Error payload.
    /// # Returns
    /// A JSON-RPC 2.0 response with no result.
    /// # Examples
    /// ```
    /// use codetether_mcp_protocol::{JsonRpcResponse, JsonRpcError, RequestId};
    /// assert!(JsonRpcResponse::error(RequestId::Number(1), JsonRpcError::parse_error("bad")).result.is_none());
    /// ```
    pub fn error(id: RequestId, error: JsonRpcError) -> Self {
        Self {
            jsonrpc: JSONRPC_VERSION.to_string(),
            id,
            result: None,
            error: Some(error),
        }
    }
}
