//! Transport-independent Model Context Protocol (MCP) messages.
//!
//! The crate exposes JSON-RPC envelopes, initialization capabilities, tools,
//! resources, prompts, sampling, and logging types. All public types are
//! available at the crate root; transport and application logic live elsewhere.
//! Wire names, defaults, and optional fields match CodeTether's existing MCP API.
//!
//! # Usage
//!
//! ```
//! use codetether_mcp_protocol::{JsonRpcRequest, RequestId, JSONRPC_VERSION};
//! let request = JsonRpcRequest::new(1, "tools/list", None);
//! assert_eq!(request.id, RequestId::Number(1));
//! assert_eq!(request.jsonrpc, JSONRPC_VERSION);
//! assert_eq!(serde_json::to_value(request).unwrap()["method"], "tools/list");
//! ```
//!
//! See <https://modelcontextprotocol.io/specification> for the protocol.

#![forbid(unsafe_code)]
#![deny(missing_docs)]

mod initialization;
mod logging;
mod prompts;
mod resources;
mod rpc;
mod sampling;
mod tools;
mod version;

pub use initialization::*;
pub use logging::*;
pub use prompts::*;
pub use resources::*;
pub use rpc::*;
pub use sampling::*;
pub use tools::*;
pub use version::*;
