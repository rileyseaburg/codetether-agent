//! llama-server options for local Qwen4 streams.
use codetether_provider_core::{CompletionRequest, ContentPart, Message, Role};
use serde_json::{Value, json};

fn greeting(messages: &[Message]) -> bool {
    let Some((last, prefix)) = messages.split_last() else {
        return false;
    };
    prefix
        .iter()
        .all(|m| matches!(m.role, Role::System | Role::Developer))
        && last.role == Role::User
        && matches!(last.content.as_slice(), [ContentPart::Text { text }] if Message::is_greeting_text(text))
}

fn thinking_override_from_env() -> Option<bool> {
    ["CODETETHER_QWEN4_THINKING", "QWEN4_THINKING"]
        .iter()
        .find_map(|var| std::env::var(var).ok())
        .and_then(|value| match value.trim().to_ascii_lowercase().as_str() {
            "1" | "true" | "yes" | "on" => Some(true),
            "0" | "false" | "no" | "off" => Some(false),
            _ => None,
        })
}

pub(in super::super) fn streaming_options(body: &mut Value, request: &CompletionRequest) {
    configure(body, request, thinking_override_from_env());
}

fn configure(body: &mut Value, request: &CompletionRequest, override_thinking: Option<bool>) {
    // Ask llama-server to keep the system + tool prefix in its KV cache across turns.
    body["cache_prompt"] = json!(true);
    body["return_progress"] = json!(true);
    if !request.stop.is_empty() {
        body["stop"] = json!(request.stop);
    }
    let thinking = override_thinking
        .or_else(super::scope::current)
        .or_else(|| (request.tools.is_empty() && greeting(&request.messages)).then_some(false));
    if let Some(enable_thinking) = thinking {
        body["chat_template_kwargs"] = json!({ "enable_thinking": enable_thinking });
    }
}

#[cfg(test)]
mod tests;
