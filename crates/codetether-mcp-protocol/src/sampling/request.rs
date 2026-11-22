use super::{ModelPreferences, SamplingMessage};
use serde::{Deserialize, Serialize};

/// Request for client-side model sampling.
/// # Examples
/// ```
/// let request = codetether_mcp_protocol::CreateMessageParams {
///     messages: vec![], model_preferences: None, system_prompt: None, max_tokens: None,
/// };
/// assert!(request.messages.is_empty());
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CreateMessageParams {
    /// Conversation inputs.
    pub messages: Vec<SamplingMessage>,
    /// Optional model preferences.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_preferences: Option<ModelPreferences>,
    /// Optional system instruction.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub system_prompt: Option<String>,
    /// Optional signed token limit, preserved without validation.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub max_tokens: Option<i32>,
}
