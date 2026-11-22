use super::PromptContent;
use serde::{Deserialize, Serialize};

/// One role-labelled prompt message.
/// # Examples
/// ```
/// use codetether_mcp_protocol::{PromptMessage, PromptRole, PromptContent};
/// let message = PromptMessage { role: PromptRole::User, content: PromptContent::Text { text: "hi".into() } };
/// assert!(matches!(message.role, PromptRole::User));
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PromptMessage {
    /// Speaker.
    pub role: PromptRole,
    /// Message payload.
    pub content: PromptContent,
}
/// Prompt speaker, serialized as a lowercase string.
/// # Examples
/// ```
/// use codetether_mcp_protocol::PromptRole;
/// match PromptRole::User {
///     PromptRole::User => assert_eq!(serde_json::to_value(PromptRole::User).unwrap(), "user"),
///     PromptRole::Assistant => unreachable!(),
/// }
/// ```
#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum PromptRole {
    /// User message.
    User,
    /// Assistant message.
    Assistant,
}
