use serde::{Deserialize, Serialize};
use serde_json::Value;

/// Capabilities advertised by an initializing client.
/// # Examples
/// ```
/// use codetether_mcp_protocol::ClientCapabilities;
/// assert!(ClientCapabilities::default().roots.is_none());
/// ```
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct ClientCapabilities {
    /// Optional root-list support.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub roots: Option<RootsCapability>,
    /// Optional server-initiated sampling support.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub sampling: Option<SamplingCapability>,
    /// Optional vendor-defined capabilities.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub experimental: Option<Value>,
}

/// Root-list capability; the wire field remains `list_changed`.
/// # Examples
/// ```
/// use codetether_mcp_protocol::RootsCapability;
/// assert!(!RootsCapability::default().list_changed);
/// ```
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct RootsCapability {
    /// Whether notifications about changed roots are supported.
    #[serde(default)]
    pub list_changed: bool,
}

/// Empty marker advertising client sampling support.
/// # Examples
/// ```
/// use codetether_mcp_protocol::SamplingCapability;
/// assert_eq!(serde_json::to_value(SamplingCapability {}).unwrap(), serde_json::json!({}));
/// ```
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
pub struct SamplingCapability {}
