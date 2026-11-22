use crate::{JSONRPC_VERSION, RequestId};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// JSON-RPC 2.0 request with an ID and optional parameters.
///
/// # Examples
///
/// ```
/// use codetether_mcp_protocol::JsonRpcRequest;
/// let request = JsonRpcRequest::new(1, "tools/list", None);
/// assert_eq!(request.method, "tools/list");
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonRpcRequest {
    /// Protocol version; deserialization does not validate its value.
    pub jsonrpc: String,
    /// Correlation identifier echoed in responses.
    pub id: RequestId,
    /// Method to invoke.
    pub method: String,
    /// Method parameters; absent values are omitted on serialization.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub params: Option<Value>,
}

impl JsonRpcRequest {
    /// Create a request using [`JSONRPC_VERSION`].
    ///
    /// # Arguments
    ///
    /// * `id` — String or integer correlation identifier.
    /// * `method` — Method name without validation.
    /// * `params` — Optional method-specific parameters.
    ///
    /// # Returns
    /// A request containing the supplied values and JSON-RPC version `2.0`.
    pub fn new(id: impl Into<RequestId>, method: impl Into<String>, params: Option<Value>) -> Self {
        Self {
            jsonrpc: JSONRPC_VERSION.to_string(),
            id: id.into(),
            method: method.into(),
            params,
        }
    }
}
