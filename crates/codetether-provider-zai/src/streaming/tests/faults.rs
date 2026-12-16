//! Do not confuse invalid stream frames with incomplete inner arguments.
use super::super::{buffer::append, state::State};
use crate::{FinishReason, StreamChunk};

#[test]
fn broken_frame_prevents_acceptance_of_partial_arguments() {
    let mut state = State::default();
    let sse = br#"data: {"choices":[{"delta":{"tool_calls":[{"id":"a","function":{"name":"rg","arguments":"{\"path\":"}}]}}]}
data: {"private":
data: [DONE]
"#;
    let chunks = append(&mut state, sse);
    assert!(matches!(chunks.last(), Some(StreamChunk::Error(e))
        if e.contains("SSE decode failure in frame 2") && !e.contains("private")));
    assert!(append(&mut state, b"data: [DONE]\n").is_empty());
}

#[test]
fn truncated_inner_json_reaches_tool_repair_with_length_and_usage() {
    let sse = br#"data: {"choices":[{"delta":{"tool_calls":[{"id":"a","function":{"name":"rg","arguments":"{\"path\":"}}]}}]}
data: {"choices":[{"delta":null,"finish_reason":"length"}]}
data: {"usage":{"completion_tokens":2000,"completion_tokens_details":{"reasoning_tokens":1990}}}
data: [DONE]
"#;
    let mut state = State::default();
    let chunks = append(&mut state, sse);
    assert!(matches!(&chunks[..], [
        StreamChunk::ToolCallStart {..},
        StreamChunk::ToolCallDelta {arguments_delta, ..},
        StreamChunk::ToolCallEnd {..},
        StreamChunk::FinishReason(FinishReason::Length),
        StreamChunk::Done {usage: Some(usage)}
    ] if arguments_delta.len() == 8 && usage.completion_tokens == 2000));
}

#[test]
fn provider_error_frame_is_distinct_from_a_decode_failure() {
    let mut state = State::default();
    let chunks = append(&mut state, b"data: {\"error\":{\"message\":\"private\"}}\n");
    assert!(matches!(&chunks[..], [StreamChunk::Error(e)]
        if e.contains("provider error in frame 1") && !e.contains("private")));
}
