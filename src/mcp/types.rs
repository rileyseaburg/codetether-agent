//! Compatibility facade for transport-independent MCP protocol types.
//!
//! All messages, metadata constructors, and protocol constants live in
//! [`codetether_mcp_protocol`]. Re-exporting them preserves this module's public
//! API and type identity without retaining a second implementation.
//!
//! # Examples
//! ```
//! use codetether_agent::mcp::types::{JsonRpcRequest, RequestId, JSONRPC_VERSION};
//! let request = JsonRpcRequest::new(1, "tools/list", None);
//! assert_eq!(request.id, RequestId::Number(1));
//! assert_eq!(request.jsonrpc, JSONRPC_VERSION);
//! ```

pub use codetether_mcp_protocol::*;
