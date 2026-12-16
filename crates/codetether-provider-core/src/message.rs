use crate::{ContentPart, Role};
use serde::{Deserialize, Serialize};

/// A message in a conversation, with ordered content blocks.
///
/// # Examples
///
/// ```rust
/// use codetether_provider_core::{Message, Role, ContentPart};
/// let message = Message {
///     role: Role::User,
///     content: vec![ContentPart::Text { text: "hello".into() }],
/// };
/// assert_eq!(message.role, Role::User);
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    /// Who sent this message.
    pub role: Role,
    /// Ordered content blocks (text, images, tool calls, etc.).
    pub content: Vec<ContentPart>,
}

impl Message {
    /// Recognize a standalone greeting without treating a greeting plus a task as chat.
    ///
    /// # Arguments
    /// * `text` — The entire human message, before prompt enrichment.
    /// # Returns
    /// True only for a short, complete salutation.
    /// # Examples
    /// ```
    /// use codetether_provider_core::Message;
    /// assert!(Message::is_greeting_text("Hello!"));
    /// assert!(!Message::is_greeting_text("Hello, fix the build"));
    /// ```
    pub fn is_greeting_text(text: &str) -> bool {
        if text.len() > 64 {
            return false;
        }
        matches!(
            text.trim()
                .trim_end_matches(['!', '.', '?'])
                .trim_end()
                .to_ascii_lowercase()
                .as_str(),
            "hello"
                | "hi"
                | "hey"
                | "hello there"
                | "hi there"
                | "hey there"
                | "good morning"
                | "good afternoon"
                | "good evening"
                | "👋"
        )
    }
}
#[cfg(test)]
#[path = "greeting_tests.rs"]
mod greeting_tests;
