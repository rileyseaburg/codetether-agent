use serde::{Deserialize, Serialize};

/// Tool-list capability; serializes `list_changed`, not `listChanged`.
/// # Examples
/// ```
/// use codetether_mcp_protocol::ToolsCapability;
/// assert!(!ToolsCapability::default().list_changed);
/// ```
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ToolsCapability {
    /// Whether tool-list changes can be announced.
    #[serde(default)]
    pub list_changed: bool,
}
/// Resource subscriptions and list-change support.
/// # Examples
/// ```
/// use codetether_mcp_protocol::ResourcesCapability;
/// assert!(!ResourcesCapability::default().subscribe);
/// ```
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ResourcesCapability {
    /// Whether resource subscriptions are supported.
    #[serde(default)]
    pub subscribe: bool,
    /// Whether resource-list changes can be announced.
    #[serde(default)]
    pub list_changed: bool,
}
/// Prompt-list change support.
/// # Examples
/// ```
/// use codetether_mcp_protocol::PromptsCapability;
/// assert!(!PromptsCapability::default().list_changed);
/// ```
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct PromptsCapability {
    /// Whether prompt-list changes can be announced.
    #[serde(default)]
    pub list_changed: bool,
}
/// Empty marker advertising server log support.
/// # Examples
/// ```
/// use codetether_mcp_protocol::LoggingCapability;
/// assert_eq!(serde_json::to_value(LoggingCapability {}).unwrap(), serde_json::json!({}));
/// ```
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct LoggingCapability {}
