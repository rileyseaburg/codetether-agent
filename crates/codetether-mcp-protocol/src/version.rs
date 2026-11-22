/// MCP protocol revision used by the existing CodeTether implementation.
///
/// ```
/// assert_eq!(codetether_mcp_protocol::PROTOCOL_VERSION, "2024-11-05");
/// ```
pub const PROTOCOL_VERSION: &str = "2024-11-05";

/// JSON-RPC version written by envelope constructors.
///
/// ```
/// assert_eq!(codetether_mcp_protocol::JSONRPC_VERSION, "2.0");
/// ```
pub const JSONRPC_VERSION: &str = "2.0";
