//! Convert a completed Human Relay response into [`StreamChunk`] events.

use codetether_provider_core::{CompletionResponse, ContentPart, StreamChunk};

pub(super) fn from_response(response: CompletionResponse) -> Vec<StreamChunk> {
    let mut chunks = Vec::new();
    for part in response.message.content {
        match part {
            ContentPart::Text { text } if !text.is_empty() => {
                chunks.push(StreamChunk::Text(text));
            }
            ContentPart::ToolCall {
                id,
                name,
                arguments,
                ..
            } => {
                chunks.push(StreamChunk::ToolCallStart {
                    id: id.clone(),
                    name,
                });
                chunks.push(StreamChunk::ToolCallDelta {
                    id: id.clone(),
                    arguments_delta: arguments,
                });
                chunks.push(StreamChunk::ToolCallEnd { id });
            }
            ContentPart::Thinking { text, .. } if !text.is_empty() => {
                chunks.push(StreamChunk::Thinking(text));
            }
            ContentPart::Text { .. }
            | ContentPart::Thinking { .. }
            | ContentPart::Image { .. }
            | ContentPart::File { .. }
            | ContentPart::ToolResult { .. } => {}
        }
    }
    chunks.push(StreamChunk::Done {
        usage: Some(response.usage),
    });
    chunks
}
