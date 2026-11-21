//! Build `CAGenerateContentRequest` envelopes matching `gemini-cli/converter.ts`.
use codetether_provider_core::CompletionRequest;
use serde_json::{Value, json};

mod contents;
mod parts;
mod tools;

/// Build the Code Assist `generateContent` / `streamGenerateContent` JSON body.
///
/// # Examples
/// ```rust
/// use codetether_provider_core::{CompletionRequest, ContentPart, Message, Role};
/// use codetether_provider_gemini_cli::request::build_body;
///
/// let req = CompletionRequest {
///     messages: vec![Message { role: Role::User, content: vec![ContentPart::Text { text: "hi".into() }] }],
///     tools: vec![], model: "gemini-2.5-pro".into(),
///     temperature: None, top_p: None, max_tokens: None, stop: vec![],
/// };
/// let body = build_body(&req, "prompt-1", Some("proj-1"), Some("sess-1"));
/// assert_eq!(body["model"], "gemini-2.5-pro");
/// assert_eq!(body["project"], "proj-1");
/// ```
pub fn build_body(
    req: &CompletionRequest,
    user_prompt_id: &str,
    project: Option<&str>,
    session_id: Option<&str>,
) -> Value {
    let (system_instruction, contents) = contents::convert_messages(&req.messages);
    let mut inner = json!({ "contents": contents });
    if let Some(sys) = system_instruction {
        inner["systemInstruction"] = sys;
    }
    if let Some(tools_val) = tools::convert_tools(&req.tools) {
        inner["tools"] = tools_val;
    }
    if let Some(gen_cfg) = generation_config(req) {
        inner["generationConfig"] = gen_cfg;
    }
    if let Some(sid) = session_id {
        inner["sessionId"] = json!(sid);
    }
    let mut envelope = json!({
        "model": req.model,
        "requestId": format!("agent/{user_prompt_id}"),
        "userAgent": "antigravity",
        "requestType": "agent",
        "request": inner,
    });
    if let Some(proj) = project {
        envelope["project"] = json!(proj);
    }
    envelope
}

fn generation_config(req: &CompletionRequest) -> Option<Value> {
    let mut cfg = serde_json::Map::new();
    if let Some(t) = req.temperature {
        cfg.insert("temperature".into(), json!(t));
    }
    if let Some(p) = req.top_p {
        cfg.insert("topP".into(), json!(p));
    }
    if let Some(m) = req.max_tokens {
        cfg.insert("maxOutputTokens".into(), json!(m));
    }
    if !req.stop.is_empty() {
        cfg.insert("stopSequences".into(), json!(req.stop));
    }
    (!cfg.is_empty()).then_some(Value::Object(cfg))
}

#[cfg(test)]
pub(crate) use tools::convert_tools;
