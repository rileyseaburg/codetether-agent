//! Length stops must reach the shared response guard.
use super::*;
#[tokio::test]
async fn token_limit_precedes_done() {
    let lines = [
        r#"data: {"type":"message_delta","delta":{"stop_reason":"max_tokens"}}"#,
        "",
    ];
    let chunks: Vec<_> = stream_from_sse(&lines).collect().await;
    use codetether_provider_core::FinishReason;
    assert!(matches!(
        &chunks[..],
        [
            StreamChunk::FinishReason(FinishReason::Length),
            StreamChunk::Done { .. }
        ]
    ));
}
