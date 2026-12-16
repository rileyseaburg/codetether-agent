//! Pair results in the outgoing request only. No saved history or tool execution changes.
use super::*;

pub(super) fn missing(id: &str) -> Value {
    json!({
        "role": "tool", "tool_call_id": id,
        "content": "[No tool result was recorded. Check the current state before retrying.]"
    })
}

/// A tool message can contain annotations and several results. Consuming each
/// pending ID once also excludes duplicates and results with no preceding call.
pub(super) fn fill(msg: &Message, pending: &mut HashMap<&str, usize>, out: &mut [Value]) {
    for part in &msg.content {
        if let ContentPart::ToolResult {
            tool_call_id,
            content,
        } = part
            && let Some(index) = pending.remove(tool_call_id.as_str())
        {
            out[index]["content"] = json!(content);
        }
    }
}
