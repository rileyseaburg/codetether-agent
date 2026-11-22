use serde::{Deserialize, Serialize};

/// Tagged sampling body with snake_case image media-type keys.
/// # Examples
/// ```
/// use codetether_mcp_protocol::SamplingContent;
/// match (SamplingContent::Text { text: "hi".into() }) {
///     SamplingContent::Text { text } => assert_eq!(text, "hi"),
///     SamplingContent::Image { .. } => unreachable!(),
/// }
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum SamplingContent {
    /// Text message.
    Text {
        /// Text payload.
        text: String,
    },
    /// Base64 image.
    Image {
        /// Base64 payload.
        data: String,
        /// Image media type.
        mime_type: String,
    },
}
