//! Parse optional llama-server prefill telemetry independently of content.
use codetether_provider_core::StreamChunk;
use serde_json::Value;

pub(super) fn parse(progress: &Value) -> Option<StreamChunk> {
    let total = usize::try_from(progress.get("total")?.as_u64()?).ok()?;
    let processed = usize::try_from(progress.get("processed")?.as_u64()?).ok()?;
    (total > 0 && processed <= total).then_some(StreamChunk::PromptProgress { processed, total })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn frame(data: &str, produced: &mut bool) -> Vec<StreamChunk> {
        super::super::frame_chunks(
            &serde_json::from_str(data).unwrap(),
            produced,
            &mut Default::default(),
        )
    }

    #[test]
    fn progress_is_not_generated_output() {
        let mut produced = false;
        let parts = frame(
            r#"{"prompt_progress":{"total":25,"processed":13,"cache":2}}"#,
            &mut produced,
        );
        assert!(matches!(
            parts.as_slice(),
            [StreamChunk::PromptProgress {
                processed: 13,
                total: 25
            }]
        ));
        assert!(!produced);
    }

    #[test]
    fn malformed_metrics_do_not_hide_text() {
        let mut produced = false;
        let parts = frame(
            r#"{"prompt_progress":{"processed":1,"total":0},"choices":[{"delta":{"content":"ok"}}]}"#,
            &mut produced,
        );
        assert!(matches!(parts.as_slice(), [StreamChunk::Text(text)] if text == "ok"));
        assert!(produced);
    }
}
