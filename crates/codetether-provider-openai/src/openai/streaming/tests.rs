//! The SDK omits call IDs on continuation frames.
use super::*;
use serde_json::{Value, json};

#[test]
fn sdk_stream_retains_ids_and_terminates_only_after_finish() {
    let mut ids = std::collections::HashMap::new();
    let mut push = |delta: Value, finish: Option<&str>| {
        let frame = json!({
            "id":"test", "object":"chat.completion.chunk", "created":1, "model":"mock",
            "choices":[{"index":0, "delta":delta, "finish_reason":finish}]
        });
        typed_response_chunks(serde_json::from_value(frame).unwrap(), &mut ids)
    };
    let first = push(
        json!({"tool_calls":[{"index":0, "id":"a",
        "function":{"name":"read","arguments":"{"}}]}),
        None,
    );
    assert!(matches!(
        &first[..],
        [
            StreamChunk::ToolCallStart { .. },
            StreamChunk::ToolCallDelta { .. }
        ]
    ));
    let last = push(
        json!({"tool_calls":[{"index":0,"function":{"arguments":"}"}}]}),
        Some("tool_calls"),
    );
    assert!(matches!(&last[..], [
        StreamChunk::ToolCallDelta{id, ..},
        StreamChunk::FinishReason(FinishReason::ToolCalls),
        StreamChunk::Done{..}
    ] if id == "a"));
}
