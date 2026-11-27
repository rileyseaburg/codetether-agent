//! Render history as bounded quoted text, excluding opaque and binary payloads.
use codetether_provider_core::{ContentPart, Message};

pub(super) fn render(message: &Message, limit: usize) -> String {
    let mut output = format!("\n[Historical {:?}]\n", message.role);
    let prefix = output.len();
    for part in &message.content {
        let text = match part {
            ContentPart::Text { text } => text.as_str(),
            ContentPart::ToolResult { content, .. } => content.as_str(),
            ContentPart::ToolCall {
                name, arguments, ..
            } if name == "question" => arguments.as_str(),
            _ => continue,
        };
        let available = limit.saturating_sub(output.len() + 32);
        if available == 0 {
            break;
        }
        let mut end = text.len().min(available);
        while !text.is_char_boundary(end) {
            end -= 1;
        }
        output.push_str(&text[..end]);
        if end < text.len() {
            output.push_str("\n[excerpt truncated]");
        }
        output.push('\n');
    }
    if output.len() == prefix {
        String::new()
    } else {
        output
    }
}
