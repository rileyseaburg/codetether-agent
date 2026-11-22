use super::ClientCapabilities;
use serde::{Deserialize, Serialize};

/// Client initialization request, using camelCase wire keys.
/// # Examples
/// ```
/// use codetether_mcp_protocol::{ClientInfo, ClientCapabilities, InitializeParams, PROTOCOL_VERSION};
/// let request = InitializeParams {
///     protocol_version: PROTOCOL_VERSION.into(), capabilities: ClientCapabilities::default(),
///     client_info: ClientInfo { name: "client".into(), version: "1".into() },
/// };
/// assert_eq!(request.client_info.name, "client");
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct InitializeParams {
    /// Requested MCP protocol version.
    pub protocol_version: String,
    /// Capabilities offered by the client.
    pub capabilities: ClientCapabilities,
    /// Client identification.
    pub client_info: ClientInfo,
}
/// Client identification included in the handshake.
/// # Examples
/// ```
/// use codetether_mcp_protocol::ClientInfo;
/// let info = ClientInfo { name: "client".into(), version: "1".into() };
/// assert_eq!(info.version, "1");
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ClientInfo {
    /// Client application name.
    pub name: String,
    /// Client application version.
    pub version: String,
}
