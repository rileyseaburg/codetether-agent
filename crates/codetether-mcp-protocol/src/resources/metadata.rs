use serde::{Deserialize, Serialize};

/// Locally registered resource metadata with snake_case JSON keys.
/// # Examples
/// ```
/// let resource = codetether_mcp_protocol::ResourceMetadata::new("file:///a".into(), "a".into(), None, None);
/// assert_eq!(resource.name, "a");
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ResourceMetadata {
    /// Resource address.
    pub uri: String,
    /// Resource name.
    pub name: String,
    /// Optional description, serialized as null when absent.
    pub description: Option<String>,
    /// Optional media type, serialized as null when absent.
    pub mime_type: Option<String>,
    /// Registration timestamp using serde's SystemTime representation.
    pub registered_at: std::time::SystemTime,
}
impl ResourceMetadata {
    /// Register resource metadata using the current system time.
    /// # Arguments
    /// * `uri` — Resource address.
    /// * `name` — Resource name.
    /// * `description` — Optional description.
    /// * `mime_type` — Optional media type.
    /// # Returns
    /// Metadata with an immediately captured timestamp.
    /// # Examples
    /// ```
    /// let resource = codetether_mcp_protocol::ResourceMetadata::new("a".into(), "a".into(), None, None);
    /// assert!(resource.description.is_none());
    /// ```
    pub fn new(
        uri: String,
        name: String,
        description: Option<String>,
        mime_type: Option<String>,
    ) -> Self {
        Self {
            uri,
            name,
            description,
            mime_type,
            registered_at: std::time::SystemTime::now(),
        }
    }
}
