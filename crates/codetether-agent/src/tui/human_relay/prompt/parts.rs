//! Render individual [`ContentPart`] items for Human Relay transcripts.

use codetether_provider_core::{ContentPart, Message};

pub(super) fn render_parts(message: &Message) -> String {
    message
        .content
        .iter()
        .filter_map(render_part)
        .collect::<Vec<_>>()
        .join("\n")
}

fn render_part(part: &ContentPart) -> Option<String> {
    match part {
        ContentPart::Text { text } if !text.trim().is_empty() => Some(text.clone()),
        ContentPart::Text { .. } | ContentPart::Thinking { .. } => None,
        ContentPart::Image { mime_type, .. } => Some(format!(
            "[Attached image: {}]",
            mime_type.as_deref().unwrap_or("image")
        )),
        ContentPart::File { path, .. } => Some(format!("[Attached file: {path}]")),
        ContentPart::ToolCall {
            name, arguments, ..
        } => Some(format!(
            "<tool_call>\n{{\"name\": {name:?}, \"arguments\": {arguments}}}\n</tool_call>"
        )),
        ContentPart::ToolResult {
            tool_call_id,
            content,
        } => Some(format!("(tool_call_id: {tool_call_id})\n{content}")),
    }
}
