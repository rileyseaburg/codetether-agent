use super::ServerCapabilities;
use serde::{Deserialize, Serialize};

/// Server initialization response, using camelCase wire keys.
/// # Examples
/// ```
/// use codetether_mcp_protocol::{ServerInfo, ServerCapabilities, InitializeResult, PROTOCOL_VERSION};
/// let result = InitializeResult {
///     protocol_version: PROTOCOL_VERSION.into(), capabilities: ServerCapabilities::default(),
///     server_info: ServerInfo { name: "server".into(), version: "1".into() }, instructions: None,
/// };
/// assert!(result.instructions.is_none());
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InitializeResult {
    /// Negotiated MCP version.
    pub protocol_version: String,
    /// Capabilities offered by the server.
    pub capabilities: ServerCapabilities,
    /// Server identification.
    pub server_info: ServerInfo,
    /// Optional usage instructions, omitted when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub instructions: Option<String>,
}
/// Server identification included in the handshake.
/// # Examples
/// ```
/// use codetether_mcp_protocol::ServerInfo;
/// let info = ServerInfo { name: "server".into(), version: "1".into() };
/// assert_eq!(info.name, "server");
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ServerInfo {
    /// Server application name.
    pub name: String,
    /// Server application version.
    pub version: String,
}
