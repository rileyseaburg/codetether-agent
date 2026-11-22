use super::{LoggingCapability, PromptsCapability, ResourcesCapability, ToolsCapability};
use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Capabilities returned by an initializing server.
/// # Examples
/// ```
/// use codetether_mcp_protocol::ServerCapabilities;
/// assert!(ServerCapabilities::default().tools.is_none());
/// ```
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ServerCapabilities {
    /// Optional tool support.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub tools: Option<ToolsCapability>,
    /// Optional resource support.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub resources: Option<ResourcesCapability>,
    /// Optional prompt support.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub prompts: Option<PromptsCapability>,
    /// Optional log notification support.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub logging: Option<LoggingCapability>,
    /// Optional vendor-defined capabilities.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub experimental: Option<Value>,
}
