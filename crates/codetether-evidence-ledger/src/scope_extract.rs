//! Extract unverified bulleted deliverables from the available user messages.
use codetether_provider_core::{ContentPart, Message, Role};

/// Extract bullet-list deliverables from the available user messages.
/// # Arguments
/// `messages` is the ordered conversation.
/// # Returns
/// Unique nonempty dash/star bullet entries.
/// # Examples
/// ```rust
/// assert!(codetether_evidence_ledger::scope_extract::from_messages(&[]).is_empty());
/// ```
pub fn from_messages(messages: &[Message]) -> Vec<String> {
    messages
        .iter()
        .filter(|msg| matches!(msg.role, Role::User))
        .map(text_parts)
        .flat_map(|text| super::scope_lines::parse(&text))
        .fold(Vec::new(), |mut items, item| {
            if !items.contains(&item) {
                items.push(item);
            }
            items
        })
}

fn text_parts(msg: &Message) -> String {
    msg.content
        .iter()
        .filter_map(|part| match part {
            ContentPart::Text { text } => Some(text.as_str()),
            _ => None,
        })
        .collect::<Vec<_>>()
        .join("\n")
}
