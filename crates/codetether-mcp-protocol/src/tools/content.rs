use crate::ResourceContents;
use serde::{Deserialize, Serialize};

/// Tagged text, image, or embedded resource returned by a tool.
/// Image output uses `mimeType`, accepting legacy `mime_type` on input.
/// # Examples
/// ```
/// use codetether_mcp_protocol::ToolContent;
/// let block = ToolContent::Text { text: "hello".into() };
/// match block {
///     ToolContent::Text { text } => assert_eq!(text, "hello"),
///     ToolContent::Image { .. } | ToolContent::Resource { .. } => unreachable!(),
/// }
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum ToolContent {
    /// Human-readable text.
    Text {
        /// Text payload.
        text: String,
    },
    /// Base64 image bytes, not a data URL.
    Image {
        /// Base64 payload.
        data: String,
        /// Image media type.
        #[serde(rename = "mimeType", alias = "mime_type")]
        mime_type: String,
    },
    /// Embedded resource.
    Resource {
        /// Embedded resource payload.
        resource: ResourceContents,
    },
}
