//! Parse a single Code Assist SSE JSON data payload into `StreamChunk`s.
use crate::response::{usage, wire};
use codetether_provider_core::{ContentPart, StreamChunk, Usage};
use uuid::Uuid;

/// Parse one SSE `data:` JSON payload into stream chunks and optional usage.
///
/// # Examples
/// ```rust
/// use codetether_provider_gemini_cli::stream::parse_sse_data;
///
/// let (chunks, _) = parse_sse_data(r#"{"response":{"candidates":[{"content":{"parts":[{"text":"hi"}]}}]}}"#);
/// assert_eq!(chunks.len(), 1);
/// ```
pub fn parse_sse_data(data: &str) -> (Vec<StreamChunk>, Option<Usage>) {
    let Ok(envelope) = serde_json::from_str::<wire::CaGenerateContentResponse>(data) else {
        return (Vec::new(), None);
    };
    let Some(inner) = envelope.response else {
        return (Vec::new(), None);
    };
    let parsed_usage = inner
        .usage_metadata
        .as_ref()
        .map(|u| usage::convert(Some(u)));
    let mut chunks = Vec::new();
    for candidate in inner.candidates {
        let Some(content) = candidate.content else {
            continue;
        };
        for part in content.parts {
            if let Some(fc) = part.function_call {
                let id = format!("gcli_{}", Uuid::new_v4().simple());
                let arguments =
                    serde_json::to_string(&fc.args).unwrap_or_else(|_| "{}".to_string());
                chunks.push(StreamChunk::ToolCallStart {
                    id: id.clone(),
                    name: fc.name.clone(),
                });
                chunks.push(StreamChunk::ToolCallDelta {
                    id: id.clone(),
                    arguments_delta: arguments.clone(),
                });
                chunks.push(StreamChunk::ToolCallEnd { id: id.clone() });
                chunks.push(StreamChunk::OutputItemDone {
                    content: ContentPart::ToolCall {
                        id,
                        name: fc.name,
                        arguments,
                        thought_signature: part.thought_signature,
                    },
                });
            } else if let Some(text) = part.text {
                if part.thought == Some(true) {
                    chunks.push(StreamChunk::Thinking(text));
                } else if !text.is_empty() {
                    chunks.push(StreamChunk::Text(text));
                }
            }
        }
    }
    (chunks, parsed_usage)
}
