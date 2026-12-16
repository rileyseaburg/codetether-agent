//! Bounded transcript rendering for recall documents.

use codetether_provider_core::Message;

const MAX_EXCERPT_BYTES: usize = 4 * 1024;

/// Render consecutive transcript messages exactly as a recall excerpt.
///
/// Each message is numbered from `start`, so re-rendering a run of messages
/// reproduces the excerpt that was stored for it.
///
/// # Arguments
///
/// * `messages` — Consecutive transcript messages.
/// * `start` — Source index of the first message.
///
/// # Returns
///
/// The bounded excerpt, cut at 4 KiB with a visible truncation marker.
///
/// # Examples
///
/// ```
/// use codetether_provider_core::{ContentPart, Message, Role};
///
/// let messages = [Message {
///     role: Role::User,
///     content: vec![ContentPart::Text { text: "hello".into() }],
/// }];
/// let excerpt = codetether_recall_index::render_excerpt(&messages, 7);
/// assert!(excerpt.starts_with("[7 "));
/// assert!(excerpt.ends_with("hello\n---\n"));
/// ```
pub fn render(messages: &[Message], start: usize) -> String {
    let mut output = String::new();
    for (offset, message) in messages.iter().enumerate() {
        let role = codetether_context_policy::transcript::role_label(message.role);
        output.push_str(&format!("[{} {role}]\n", start + offset));
        for part in &message.content {
            output.push_str(&crate::part::render_part(part));
        }
        output.push_str("---\n");
        if output.len() >= MAX_EXCERPT_BYTES {
            break;
        }
    }
    truncate(output)
}

fn truncate(mut output: String) -> String {
    if output.len() <= MAX_EXCERPT_BYTES {
        return output;
    }
    let mut end = MAX_EXCERPT_BYTES;
    while !output.is_char_boundary(end) {
        end -= 1;
    }
    output.truncate(end);
    output.push_str("\n[...truncated]");
    output
}
