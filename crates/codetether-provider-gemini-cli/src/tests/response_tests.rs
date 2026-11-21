//! Tests for Code Assist response and SSE chunk parsing.
use crate::response::parse_str;
use crate::stream::parse_sse_data;
use codetether_provider_core::{ContentPart, FinishReason, StreamChunk};

#[test]
fn parses_text_thinking_and_tool_calls() {
    let raw = r#"{
        "response": {
            "candidates": [{
                "content": {
                    "parts": [
                        { "text": "thinking...", "thought": true },
                        { "text": "done" },
                        { "functionCall": { "name": "ls", "args": { "dir": "." } }, "thoughtSignature": "tsig" }
                    ]
                },
                "finishReason": "STOP"
            }],
            "usageMetadata": { "promptTokenCount": 10, "candidatesTokenCount": 5, "totalTokenCount": 15, "cachedContentTokenCount": 3 }
        }
    }"#;
    let resp = parse_str(raw).unwrap();
    assert_eq!(resp.finish_reason, FinishReason::ToolCalls);
    assert_eq!(resp.usage.total_tokens, 15);
    assert_eq!(resp.usage.cache_read_tokens, Some(3));
    assert!(
        matches!(&resp.message.content[0], ContentPart::Thinking { text, .. } if text == "thinking...")
    );
    assert!(matches!(&resp.message.content[1], ContentPart::Text { text } if text == "done"));
    assert!(
        matches!(&resp.message.content[2], ContentPart::ToolCall { name, thought_signature, .. } if name == "ls" && thought_signature.as_deref() == Some("tsig"))
    );
}

#[test]
fn parses_sse_event_chunks() {
    let raw = r#"{"response":{"candidates":[{"content":{"parts":[{"text":"hello"}]}}],"usageMetadata":{"promptTokenCount":2,"candidatesTokenCount":1,"totalTokenCount":3}}}"#;
    let (chunks, usage) = parse_sse_data(raw);
    assert!(matches!(chunks.as_slice(), [StreamChunk::Text(t)] if t == "hello"));
    assert_eq!(usage.unwrap().total_tokens, 3);
}
