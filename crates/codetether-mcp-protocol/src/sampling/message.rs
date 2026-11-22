use super::SamplingContent;
use crate::PromptRole;
use serde::{Deserialize, Serialize};

/// Role-labelled input for a sampling request.
/// # Examples
/// ```
/// use codetether_mcp_protocol::{SamplingMessage, SamplingContent, PromptRole};
/// let message = SamplingMessage { role: PromptRole::User, content: SamplingContent::Text { text: "hi".into() } };
/// assert!(matches!(message.role, PromptRole::User));
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SamplingMessage {
    /// Speaker.
    pub role: PromptRole,
    /// Message body.
    pub content: SamplingContent,
}
/// Sampled model reply with an optional stop reason.
/// # Examples
/// ```
/// use codetether_mcp_protocol::{CreateMessageResult, SamplingContent, PromptRole};
/// let reply = CreateMessageResult { role: PromptRole::Assistant, content: SamplingContent::Text { text: "hi".into() }, model: "example".into(), stop_reason: None };
/// assert_eq!(reply.model, "example");
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateMessageResult {
    /// Reply speaker.
    pub role: PromptRole,
    /// Sampled content.
    pub content: SamplingContent,
    /// Selected model name.
    pub model: String,
    /// Optional stop reason.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub stop_reason: Option<String>,
}
