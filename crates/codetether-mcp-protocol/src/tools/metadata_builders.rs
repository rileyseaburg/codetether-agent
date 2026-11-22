use super::ToolMetadata;
use serde_json::Value;

impl ToolMetadata {
    /// Create metadata registered at the current system time.
    /// # Arguments
    /// * `name` — Tool name.
    /// * `description` — Optional description.
    /// * `input_schema` — JSON Schema for arguments.
    /// # Returns
    /// Metadata without an endpoint or custom metadata.
    /// # Examples
    /// ```
    /// let tool = codetether_mcp_protocol::ToolMetadata::new("x".into(), None, serde_json::Value::Null);
    /// assert!(tool.metadata.is_none());
    /// ```
    pub fn new(name: String, description: Option<String>, input_schema: Value) -> Self {
        Self {
            name,
            description,
            input_schema,
            endpoint: None,
            metadata: None,
            registered_at: std::time::SystemTime::now(),
        }
    }
    /// Set an endpoint, consuming and returning this metadata.
    /// # Arguments
    /// * `endpoint` — Endpoint string to store without validation.
    /// # Returns
    /// This metadata with the endpoint replaced.
    /// # Examples
    /// ```
    /// let tool = codetether_mcp_protocol::ToolMetadata::new("x".into(), None, serde_json::Value::Null).with_endpoint("local".into());
    /// assert_eq!(tool.endpoint.as_deref(), Some("local"));
    /// ```
    pub fn with_endpoint(mut self, endpoint: String) -> Self {
        self.endpoint = Some(endpoint);
        self
    }
    /// Set custom metadata, consuming and returning this value.
    /// # Arguments
    /// * `metadata` — Arbitrary JSON to store.
    /// # Returns
    /// This metadata with the custom payload replaced.
    /// # Examples
    /// ```
    /// let tool = codetether_mcp_protocol::ToolMetadata::new("x".into(), None, serde_json::Value::Null).with_metadata(serde_json::json!(1));
    /// assert_eq!(tool.metadata, Some(serde_json::json!(1)));
    /// ```
    pub fn with_metadata(mut self, metadata: Value) -> Self {
        self.metadata = Some(metadata);
        self
    }
}
