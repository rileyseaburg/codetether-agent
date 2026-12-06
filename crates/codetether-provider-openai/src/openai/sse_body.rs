//! Build a JSON request body for the raw-SSE reasoning stream.
//!
//! Mirrors the typed `async-openai` request the OpenAI provider would send,
//! but as plain `serde_json` so vendor reasoning fields survive end-to-end.

use serde_json::{Value, json};

use super::sse_tools::tools_json;
use codetether_provider_core::CompletionRequest;

use super::OpenAIProvider;
use super::alias;
use super::sse_msg::messages_json;
use super::sse_repair::repair_tool_results;

impl OpenAIProvider {
    /// Build the streaming chat-completion request body.
    pub(super) fn reasoning_body(&self, request: &CompletionRequest) -> Value {
        let model = alias::normalize_model_id(&self.provider_name, &request.model);
        let messages = repair_tool_results(messages_json(&request.messages));
        let mut body = json!({
            "model": model.as_ref(),
            "messages": messages,
            "stream": true,
            "stream_options": { "include_usage": true },
        });
        let tools = tools_json(&request.tools);
        if !tools.is_empty() {
            body["tools"] = Value::Array(tools);
        }
        if let Some(t) = request.temperature {
            body["temperature"] = json!(t);
        }
        if let Some(p) = request.top_p {
            body["top_p"] = json!(p);
        }
        if let Some(max) = request.max_tokens {
            let key = if self.is_lmstudio() {
                "max_tokens"
            } else {
                "max_completion_tokens"
            };
            body[key] = json!(max);
        }
        if self.provider_name == "groq" {
            super::groq::streaming_options(&mut body, request);
        } else if self.is_unsloth() {
            super::unsloth::streaming_options(&mut body, request);
        } else if self.is_qwen4() {
            super::qwen4::streaming_options(&mut body, request);
        }
        body
    }
}
