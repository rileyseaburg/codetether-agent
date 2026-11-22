use serde::{Deserialize, Serialize};

/// Resource reply with flattened text or base64 content.
/// # Examples
/// ```
/// use codetether_mcp_protocol::{ResourceContent, ResourceContents};
/// let resource = ResourceContents { uri: "file:///a".into(), mime_type: None, content: ResourceContent::Text { text: "a".into() } };
/// assert_eq!(serde_json::to_value(resource).unwrap()["text"], "a");
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ResourceContents {
    /// Resource address.
    pub uri: String,
    /// Optional media type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
    /// Content fields appear alongside the URI, without a wrapper.
    #[serde(flatten)]
    pub content: ResourceContent,
}
/// Untagged resource body: text or a base64 blob.
/// Text has precedence when both fields occur on input.
/// # Examples
/// ```
/// use codetether_mcp_protocol::ResourceContent;
/// match (ResourceContent::Blob { blob: "eA==".into() }) {
///     ResourceContent::Blob { blob } => assert_eq!(blob, "eA=="),
///     ResourceContent::Text { .. } => unreachable!(),
/// }
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(untagged)]
pub enum ResourceContent {
    /// UTF-8 text.
    Text {
        /// Text payload.
        text: String,
    },
    /// Base64-encoded binary payload.
    Blob {
        /// Base64 payload.
        blob: String,
    },
}
