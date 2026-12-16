//! Replay interleaved calls with network boundaries inside multibyte characters.
use super::super::{buffer::append, state::State};
use crate::{FinishReason, StreamChunk};
use std::collections::HashMap;

#[test]
fn distinct_unindexed_calls_keep_their_own_arguments() {
    let sse = r#"data:{"choices":[{"delta":{"reasoning_content":"plan"}}]}
data: {"choices":[{"delta":{"tool_calls":[{"index":0,"id":"a","function":{"name":"rg","arguments":"{\"path\":"}}]}}]}
data: {"choices":[{"delta":{"tool_calls":[{"id":"b","function":{"name":"read","arguments":"{\"path\":"}}]}}]}
data: {"choices":[{"delta":{"tool_calls":[{"function":{"arguments":"\"文件\"}"}}]}}]}
data: {"choices":[{"delta":{"tool_calls":[{"id":"a","function":{"arguments":"\"é\"}"}}]}}]}
data: {"choices":[{"finish_reason":"tool_calls"}]}
data: [DONE]
"#;
    let mut state = State::default();
    let chunks: Vec<_> = sse
        .as_bytes()
        .chunks(1)
        .flat_map(|b| append(&mut state, b))
        .collect();
    let mut arguments = HashMap::<_, String>::new();
    let mut ended = Vec::new();
    for chunk in &chunks {
        match chunk {
            StreamChunk::ToolCallDelta {
                id,
                arguments_delta,
            } => {
                arguments
                    .entry(id.as_str())
                    .or_default()
                    .push_str(arguments_delta);
            }
            StreamChunk::ToolCallEnd { id } => ended.push(id.as_str()),
            StreamChunk::Error(e) => panic!("{e}"),
            _ => {}
        }
    }
    assert_eq!(ended, ["a", "b"]);
    assert_eq!(arguments["a"], r#"{"path":"é"}"#);
    assert_eq!(arguments["b"], r#"{"path":"文件"}"#);
    assert!(matches!(&chunks[0], StreamChunk::Thinking(t) if t == "plan"));
    assert!(matches!(
        &chunks[chunks.len() - 2],
        StreamChunk::FinishReason(FinishReason::ToolCalls)
    ));
}
