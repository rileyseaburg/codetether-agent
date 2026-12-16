//! Tests for raw-SSE reasoning frame parsing (content + reasoning).

use super::sse_frame::frame_chunks;
use super::sse_types::SseResponse;
use codetether_provider_core::StreamChunk;

pub(super) fn parse(data: &str, produced: &mut bool) -> Vec<StreamChunk> {
    let resp: SseResponse = serde_json::from_str(data).expect("frame parses");
    frame_chunks(&resp, produced, &mut std::collections::HashMap::new())
}

#[test]
fn reasoning_only_frame_yields_thinking_and_marks_produced() {
    let mut produced = false;
    let chunks = parse(
        r#"{"choices":[{"delta":{"reasoning_content":"let me think"}}]}"#,
        &mut produced,
    );
    assert!(produced, "reasoning content must count as produced output");
    assert!(matches!(&chunks[0], StreamChunk::Thinking(t) if t == "let me think"));
}

#[test]
fn reasoning_alias_field_is_accepted() {
    let mut produced = false;
    let chunks = parse(
        r#"{"choices":[{"delta":{"reasoning":"alt field"}}]}"#,
        &mut produced,
    );
    assert!(matches!(&chunks[0], StreamChunk::Thinking(t) if t == "alt field"));
}

#[test]
fn content_frame_yields_text() {
    let mut produced = false;
    let chunks = parse(
        r#"{"choices":[{"delta":{"content":"hello"}}]}"#,
        &mut produced,
    );
    assert!(produced);
    assert!(matches!(&chunks[0], StreamChunk::Text(t) if t == "hello"));
}

#[tokio::test]
async fn fragmented_utf8_and_final_reason_survive_byte_boundaries() {
    use codetether_provider_core::FinishReason;
    use futures::StreamExt;
    let body = "data: {\"choices\":[{\"delta\":{\"content\":\"✓\"}}]}\ndata: {\"choices\":[{\"finish_reason\":\"length\"}]}\ndata: [DONE]\n";
    let bytes = body.bytes().map(|b| Ok(bytes::Bytes::from(vec![b])));
    let chunks = super::sse_drive::drive(futures::stream::iter(bytes))
        .collect::<Vec<_>>()
        .await;
    assert!(
        matches!(&chunks[..], [StreamChunk::Text(text), StreamChunk::FinishReason(FinishReason::Length), StreamChunk::Done { .. }] if text == "✓")
    );
}
