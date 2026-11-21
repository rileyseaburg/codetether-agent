//! Tests for Code Assist request envelope serialization.
use crate::request::build_body;
use codetether_provider_core::{CompletionRequest, ContentPart, Message, Role, ToolDefinition};
use serde_json::json;

#[test]
fn serializes_system_tools_and_tool_results() {
    let req = CompletionRequest {
        messages: vec![
            Message {
                role: Role::System,
                content: vec![ContentPart::Text {
                    text: "Be concise".into(),
                }],
            },
            Message {
                role: Role::User,
                content: vec![ContentPart::Text {
                    text: "Read file".into(),
                }],
            },
            Message {
                role: Role::Assistant,
                content: vec![ContentPart::ToolCall {
                    id: "call_1".into(),
                    name: "read_file".into(),
                    arguments: r#"{"path":"README.md"}"#.into(),
                    thought_signature: Some("sig-123".into()),
                }],
            },
            Message {
                role: Role::Tool,
                content: vec![ContentPart::ToolResult {
                    tool_call_id: "call_1".into(),
                    content: "hello".into(),
                }],
            },
        ],
        tools: vec![ToolDefinition {
            name: "read_file".into(),
            description: "Read a file".into(),
            parameters: json!({"type":"object"}),
        }],
        model: "gemini-2.5-pro".into(),
        temperature: Some(0.2),
        top_p: None,
        max_tokens: Some(1024),
        stop: vec!["STOP".into()],
    };
    let body = build_body(&req, "prompt-1", Some("my-proj"), Some("sess-1"));
    assert_eq!(body["model"], "gemini-2.5-pro");
    assert_eq!(body["project"], "my-proj");
    assert_eq!(body["requestId"], "agent/prompt-1");
    assert_eq!(body["userAgent"], "antigravity");
    assert_eq!(body["requestType"], "agent");
    assert_eq!(body["request"]["sessionId"], "sess-1");
    assert_eq!(
        body["request"]["systemInstruction"]["parts"][0]["text"],
        "Be concise"
    );
    assert_eq!(
        body["request"]["contents"][1]["parts"][0]["thoughtSignature"],
        "sig-123"
    );
    assert_eq!(
        body["request"]["contents"][2]["parts"][0]["functionResponse"]["name"],
        "read_file"
    );
    assert_eq!(
        body["request"]["tools"][0]["functionDeclarations"][0]["name"],
        "read_file"
    );
    assert_eq!(body["request"]["generationConfig"]["maxOutputTokens"], 1024);
}
