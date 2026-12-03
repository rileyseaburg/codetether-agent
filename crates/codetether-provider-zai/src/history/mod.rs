//! History serialization shared by application and injected-client adapters.
//!
//! Use [HistoryFormat] to preserve the caller's text/tool-reply conventions.
use crate::{Message, Role};
use serde_json::Value;
mod assistant;
mod calls;
mod format;
mod ordinary;
mod text;
mod tools;
pub use format::HistoryFormat;
#[cfg(test)]
mod tests;

/// Serialize conversation history using explicit wire conventions.
///
/// # Arguments
/// * `messages` - Conversation in stored order.
/// * `include_reasoning` - Whether to include historical assistant reasoning.
/// * `format` - Existing adapter convention to retain.
/// * `normalize_arguments` - Caller-owned tool argument normalization.
///
/// # Returns
/// Serialized messages following the selected format, including ordered user image blocks.
///
/// # Examples
/// ```
/// use codetether_provider_zai::history::{convert, HistoryFormat};
/// use codetether_provider_core::{ContentPart, Message, Role};
/// let url = "https://example.org/card.png";
/// let message = Message { role: Role::User, content: vec![
///     ContentPart::Text { text: "Read the card.".into() },
///     ContentPart::Image { url: url.into(), mime_type: Some("image/png".into()) },
/// ]};
/// for format in [HistoryFormat::SingleReply, HistoryFormat::ExpandedReplies] {
///     let out = convert(std::slice::from_ref(&message), false, format, str::to_owned);
///     assert_eq!(out[0]["content"][0]["text"], "Read the card.");
///     assert_eq!(out[0]["content"][1]["image_url"]["url"], url);
/// }
/// ```
pub fn convert(
    messages: &[Message],
    include_reasoning: bool,
    format: HistoryFormat,
    normalize_arguments: impl Fn(&str) -> String,
) -> Vec<Value> {
    messages
        .iter()
        .flat_map(|message| match message.role {
            Role::Assistant => vec![assistant::convert(
                message,
                include_reasoning,
                &normalize_arguments,
            )],
            Role::Tool => tools::convert(message, format),
            Role::User => codetether_provider_core::chat_images::convert(
                std::slice::from_ref(message),
                |user| ordinary::convert(user, format),
            ),
            Role::System | Role::Developer => vec![ordinary::convert(message, format)],
        })
        .collect()
}
