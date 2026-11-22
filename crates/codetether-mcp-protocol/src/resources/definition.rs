use serde::{Deserialize, Serialize};

/// Discoverable resource descriptor.
/// # Examples
/// ```
/// use codetether_mcp_protocol::McpResource;
/// let resource = McpResource { uri: "file:///a".into(), name: "a".into(), description: None, mime_type: None };
/// assert_eq!(resource.name, "a");
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct McpResource {
    /// Resource address.
    pub uri: String,
    /// Display name.
    pub name: String,
    /// Optional description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Optional media type.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub mime_type: Option<String>,
}
/// Paginated resource-list reply.
/// # Examples
/// ```
/// let page = codetether_mcp_protocol::ListResourcesResult { resources: vec![], next_cursor: None };
/// assert!(page.resources.is_empty());
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ListResourcesResult {
    /// Resources on this page.
    pub resources: Vec<McpResource>,
    /// Optional continuation cursor.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub next_cursor: Option<String>,
}
