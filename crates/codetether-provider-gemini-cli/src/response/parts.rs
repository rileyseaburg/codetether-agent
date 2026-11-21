//! Convert Gemini candidate parts into `ContentPart` values.
use super::wire::Part;
use codetether_provider_core::ContentPart;
use uuid::Uuid;

pub(crate) fn convert_parts(parts: Vec<Part>) -> (Vec<ContentPart>, bool) {
    let mut out = Vec::new();
    let mut has_tool_calls = false;
    for part in parts {
        if let Some(fc) = part.function_call {
            has_tool_calls = true;
            let arguments = serde_json::to_string(&fc.args).unwrap_or_else(|_| "{}".to_string());
            out.push(ContentPart::ToolCall {
                id: format!("gcli_{}", Uuid::new_v4().simple()),
                name: fc.name,
                arguments,
                thought_signature: part.thought_signature,
            });
            continue;
        }
        if let Some(text) = part.text {
            if part.thought == Some(true) {
                out.push(ContentPart::Thinking {
                    text,
                    signature: part.thought_signature,
                });
            } else if !text.is_empty() {
                out.push(ContentPart::Text { text });
            }
        }
    }
    (out, has_tool_calls)
}
