//! Handshake envelopes and advertised client/server capabilities.
//! Construct [`InitializeParams`] to negotiate with an MCP server.

mod client;
mod request;
mod result;
mod server;
mod support;

pub use client::{ClientCapabilities, RootsCapability, SamplingCapability};
pub use request::{ClientInfo, InitializeParams};
pub use result::{InitializeResult, ServerInfo};
pub use server::ServerCapabilities;
pub use support::{LoggingCapability, PromptsCapability, ResourcesCapability, ToolsCapability};
