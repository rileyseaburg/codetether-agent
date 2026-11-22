//! Tool discovery, invocation, content, and locally stored metadata.
//! Use [`CallToolParams`] for requests and [`CallToolResult`] for replies.

mod call;
mod content;
mod definition;
mod metadata;
mod metadata_builders;

pub use call::{CallToolParams, CallToolResult};
pub use content::ToolContent;
pub use definition::{ListToolsResult, McpTool};
pub use metadata::ToolMetadata;
