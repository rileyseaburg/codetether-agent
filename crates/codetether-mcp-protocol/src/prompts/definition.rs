use serde::{Deserialize, Serialize};

/// Named prompt template with optional argument declarations.
/// # Examples
/// ```
/// let prompt = codetether_mcp_protocol::McpPrompt { name: "hello".into(), description: None, arguments: vec![] };
/// assert!(prompt.arguments.is_empty());
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct McpPrompt {
    /// Template name.
    pub name: String,
    /// Optional description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Declared arguments, omitted when empty.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub arguments: Vec<PromptArgument>,
}
/// Argument accepted by a prompt template.
/// # Examples
/// ```
/// let arg = codetether_mcp_protocol::PromptArgument { name: "name".into(), description: None, required: false };
/// assert!(!arg.required);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptArgument {
    /// Argument name.
    pub name: String,
    /// Optional description.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub description: Option<String>,
    /// Whether callers must supply this argument; defaults to false.
    #[serde(default)]
    pub required: bool,
}
