use crate::JSONRPC_VERSION;
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// JSON-RPC notification, which intentionally has no request ID.
///
/// # Examples
///
/// ```
/// use codetether_mcp_protocol::JsonRpcNotification;
/// let notification = JsonRpcNotification::new("notifications/initialized", None);
/// assert!(notification.params.is_none());
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JsonRpcNotification {
    /// Protocol version string.
    pub jsonrpc: String,
    /// Notification method name.
    pub method: String,
    /// Optional method parameters, omitted when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub params: Option<Value>,
}

impl JsonRpcNotification {
    /// Create a notification using [`JSONRPC_VERSION`].
    ///
    /// # Arguments
    /// * `method` — Notification name.
    /// * `params` — Optional method-specific parameters.
    ///
    /// # Returns
    /// A notification with no ID and the supplied method and parameters.
    pub fn new(method: impl Into<String>, params: Option<Value>) -> Self {
        Self {
            jsonrpc: JSONRPC_VERSION.to_string(),
            method: method.into(),
            params,
        }
    }
}
