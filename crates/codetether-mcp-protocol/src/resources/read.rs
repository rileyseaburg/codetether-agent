use super::ResourceContents;
use serde::{Deserialize, Serialize};

/// Resource read request.
/// # Examples
/// ```
/// let read = codetether_mcp_protocol::ReadResourceParams { uri: "file:///a".into() };
/// assert_eq!(read.uri, "file:///a");
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReadResourceParams {
    /// Address to read.
    pub uri: String,
}
/// Resource read reply containing one or more bodies.
/// # Examples
/// ```
/// let reply = codetether_mcp_protocol::ReadResourceResult { contents: vec![] };
/// assert!(reply.contents.is_empty());
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReadResourceResult {
    /// Returned bodies.
    pub contents: Vec<ResourceContents>,
}
