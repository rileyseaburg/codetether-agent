//! Convert CodeTether messages into Gemini `systemInstruction` and `contents`.
use super::parts::convert_part;
use codetether_provider_core::{ContentPart, Message, Role};
use serde_json::{Value, json};
use std::collections::HashMap;

pub(crate) fn convert_messages(messages: &[Message]) -> (Option<Value>, Vec<Value>) {
    let mut tool_names: HashMap<&str, &str> = HashMap::new();
    for msg in messages {
        for part in &msg.content {
            if let ContentPart::ToolCall { id, name, .. } = part {
                tool_names.insert(id.as_str(), name.as_str());
            }
        }
    }

    let mut system_parts: Vec<Value> = Vec::new();
    let mut contents: Vec<Value> = Vec::new();

    for msg in messages {
        if matches!(msg.role, Role::System | Role::Developer) {
            for part in &msg.content {
                if let ContentPart::Text { text } = part
                    && !text.is_empty()
                {
                    system_parts.push(json!({ "text": text }));
                }
            }
            continue;
        }
        let role = match msg.role {
            Role::Assistant => "model",
            Role::User | Role::Tool | Role::System | Role::Developer => "user",
        };
        let parts: Vec<Value> = msg
            .content
            .iter()
            .filter_map(|p| convert_part(p, &tool_names))
            .collect();
        if !parts.is_empty() {
            contents.push(json!({ "role": role, "parts": parts }));
        }
    }

    let system_instruction =
        (!system_parts.is_empty()).then(|| json!({ "role": "user", "parts": system_parts }));
    (system_instruction, contents)
}
