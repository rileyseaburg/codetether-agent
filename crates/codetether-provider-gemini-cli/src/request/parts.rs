//! Convert individual `ContentPart` items into Vertex/Code Assist Gemini parts.
use codetether_provider_core::ContentPart;
use serde_json::{Value, json};
use std::collections::HashMap;

pub(crate) fn convert_part(part: &ContentPart, tool_names: &HashMap<&str, &str>) -> Option<Value> {
    match part {
        ContentPart::Text { text } => Some(json!({ "text": text })),
        ContentPart::Thinking { text, signature } => {
            let mut obj = json!({ "text": text, "thought": true });
            if let Some(sig) = signature {
                obj["thoughtSignature"] = json!(sig);
            }
            Some(obj)
        }
        ContentPart::Image { url, mime_type } => parse_data_url_part(url, mime_type.as_deref()),
        ContentPart::ToolCall {
            id: _,
            name,
            arguments,
            thought_signature,
        } => {
            let args: Value = serde_json::from_str(arguments).unwrap_or_else(|_| json!({}));
            let mut obj = json!({
                "functionCall": { "name": name, "args": args }
            });
            if let Some(sig) = thought_signature {
                obj["thoughtSignature"] = json!(sig);
            }
            Some(obj)
        }
        ContentPart::ToolResult {
            tool_call_id,
            content,
        } => {
            let name = tool_names
                .get(tool_call_id.as_str())
                .copied()
                .unwrap_or("tool");
            Some(json!({
                "functionResponse": {
                    "name": name,
                    "response": { "output": content }
                }
            }))
        }
        ContentPart::File { path, .. } => Some(json!({ "text": format!("[file: {path}]") })),
    }
}

fn parse_data_url_part(url: &str, mime_hint: Option<&str>) -> Option<Value> {
    let rest = url.strip_prefix("data:")?;
    let (meta, data) = rest.split_once(',')?;
    let mime = meta
        .split(';')
        .next()
        .filter(|s| !s.is_empty())
        .or(mime_hint)
        .unwrap_or("image/png");
    Some(json!({ "inlineData": { "mimeType": mime, "data": data } }))
}
