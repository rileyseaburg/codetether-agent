use serde::{Deserialize, Serialize};

/// Optional model hints and unconstrained floating-point priorities.
/// # Examples
/// ```
/// let preferences = codetether_mcp_protocol::ModelPreferences { hints: vec![], cost_priority: None, speed_priority: None, intelligence_priority: None };
/// assert_eq!(serde_json::to_value(preferences).unwrap(), serde_json::json!({}));
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ModelPreferences {
    /// Preferred model name patterns, omitted when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub hints: Vec<ModelHint>,
    /// Optional cost priority; no range validation is performed.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub cost_priority: Option<f32>,
    /// Optional speed priority.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub speed_priority: Option<f32>,
    /// Optional intelligence priority.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub intelligence_priority: Option<f32>,
}
/// Optional preferred model name.
/// # Examples
/// ```
/// let hint = codetether_mcp_protocol::ModelHint { name: None };
/// assert_eq!(serde_json::to_value(hint).unwrap(), serde_json::json!({}));
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelHint {
    /// Model name pattern, omitted when absent.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
}
