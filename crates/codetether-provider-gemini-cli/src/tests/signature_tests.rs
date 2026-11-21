//! Replayed tool-call thought-signature compatibility tests.
use crate::request::build_body;
use codetether_provider_core::{CompletionRequest, ContentPart, Message, Role};

#[test]
fn missing_tool_signature_uses_gemini_validation_bypass() {
    let req = CompletionRequest {
        messages: vec![Message {
            role: Role::Assistant,
            content: vec![ContentPart::ToolCall {
                id: "call-1".into(),
                name: "batch".into(),
                arguments: "{}".into(),
                thought_signature: None,
            }],
        }],
        tools: vec![],
        model: "gemini-4-neon-medium".into(),
        temperature: None,
        top_p: None,
        max_tokens: None,
        stop: vec![],
    };
    let body = build_body(&req, "test", Some("aicode-consumers"), Some("session"));
    assert_eq!(
        body["request"]["contents"][0]["parts"][0]["thoughtSignature"],
        "skip_thought_signature_validator"
    );
}
