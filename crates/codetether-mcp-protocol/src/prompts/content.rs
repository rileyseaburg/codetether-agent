use crate::ResourceContents;
use serde::{Deserialize, Serialize};

/// Tagged prompt body; unlike tool images, image keys remain `mime_type`.
/// # Examples
/// ```
/// use codetether_mcp_protocol::PromptContent;
/// match (PromptContent::Text { text: "hi".into() }) {
///     PromptContent::Text { text } => assert_eq!(text, "hi"),
///     PromptContent::Image { .. } | PromptContent::Resource { .. } => unreachable!(),
/// }
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum PromptContent {
    /// Text message.
    Text {
        /// Text payload.
        text: String,
    },
    /// Base64 image.
    Image {
        /// Base64 payload.
        data: String,
        /// Image media type, serialized as `mime_type`.
        mime_type: String,
    },
    /// Embedded resource.
    Resource {
        /// Resource payload.
        resource: ResourceContents,
    },
}
