//! Helper functions for extracting content from internal [`Message`].

use codetether_provider_core::{ContentPart, Message};
use serde_json::{Value, json};

/// Collect all text content from a message.
pub(super) fn collect_text(m: &Message) -> String {
    m.content
        .iter()
        .filter_map(|p| match p {
            ContentPart::Text { text } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

/// Collect all thinking content from a message.
pub(super) fn collect_thinking(m: &Message) -> String {
    m.content
        .iter()
        .filter_map(|p| match p {
            ContentPart::Thinking { text, .. } => Some(text.clone()),
            _ => None,
        })
        .collect()
}

/// Keep the first declaration of each ID within this assistant turn.
pub(super) fn collect_calls(m: &Message) -> (Vec<&str>, Vec<Value>) {
    let mut seen = std::collections::HashSet::new();
    m.content
        .iter()
        .filter_map(|p| match p {
            ContentPart::ToolCall {
                id,
                name,
                arguments,
                ..
            } if seen.insert(id.as_str()) => Some((
                id.as_str(),
                json!({
                    "id": id,
                    "type": "function",
                    "function": {"name": name, "arguments": arguments}
                }),
            )),
            _ => None,
        })
        .unzip()
}
