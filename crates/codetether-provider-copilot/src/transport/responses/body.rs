//! Copilot Responses API request encoding.

use crate::*;
use codetether_codex_protocol::CodexProtocol;

pub(super) fn build(request: &CompletionRequest) -> Value {
    let instructions = CodexProtocol::extract_responses_instructions(&request.messages);
    let mut body = json!({
        "model": request.model,
        "instructions": instructions,
        "input": CodexProtocol::convert_messages_to_responses_input(&request.messages),
        "stream": false,
        "store": false,
        "tool_choice": "auto",
        "parallel_tool_calls": true,
    });
    let tools = CodexProtocol::convert_responses_tools(&request.tools);
    if !tools.is_empty() {
        body["tools"] = json!(tools);
    }
    if let Some(max_tokens) = request.max_tokens {
        body["max_output_tokens"] = json!(max_tokens);
    }
    body
}

pub(super) fn required(model: &str) -> bool {
    model.starts_with("mai-code-")
}
