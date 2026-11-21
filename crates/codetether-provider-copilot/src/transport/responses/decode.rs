//! Copilot Responses output decoding.

use crate::*;
use anyhow::anyhow;
use codetether_provider_core::{FinishReason, Usage};

pub(super) fn completion(value: Value) -> Result<CompletionResponse> {
    let output = value.get("output").and_then(Value::as_array)
        .ok_or_else(|| anyhow!("Copilot Responses payload missing output"))?;
    let (content, has_tools) = content_parts(output);
    let status = value.get("status").and_then(Value::as_str);
    let finish_reason = if has_tools { FinishReason::ToolCalls }
        else if status == Some("incomplete") { FinishReason::Length }
        else { FinishReason::Stop };
    Ok(CompletionResponse {
        message: Message { role: Role::Assistant, content },
        usage: usage(value.get("usage")), finish_reason,
    })
}

fn content_parts(output: &[Value]) -> (Vec<ContentPart>, bool) {
    let mut content = Vec::new();
    let mut has_tools = false;
    for item in output {
        match item.get("type").and_then(Value::as_str) {
            Some("message") => push_message(item, &mut content),
            Some("function_call") => { has_tools |= push_tool(item, &mut content); }
            _ => {}
        }
    }
    (content, has_tools)
}

fn push_message(item: &Value, content: &mut Vec<ContentPart>) {
    if let Some(parts) = item.get("content").and_then(Value::as_array) {
        for part in parts {
            if let Some(text) = part.get("text").and_then(Value::as_str)
                && !text.is_empty() {
                    content.push(ContentPart::Text { text: text.to_string() });
                }
        }
    }
}

fn push_tool(item: &Value, content: &mut Vec<ContentPart>) -> bool {
    let Some(id) = item.get("call_id").and_then(Value::as_str) else { return false; };
    let Some(name) = item.get("name").and_then(Value::as_str) else { return false; };
    let arguments = item.get("arguments").and_then(Value::as_str).unwrap_or("{}");
    content.push(ContentPart::ToolCall { id: id.into(), name: name.into(), arguments: arguments.into(), thought_signature: None });
    true
}
