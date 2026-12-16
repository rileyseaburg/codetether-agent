//! Scripted stream with a strict ceiling on provider requests.
use crate::provider::*;
use anyhow::Result;
use async_trait::async_trait;
use futures::stream::{self, BoxStream};
use std::sync::Mutex;

#[derive(Default)]
pub(super) struct HiddenProvider(pub(super) Mutex<Vec<usize>>);

#[async_trait]
impl Provider for HiddenProvider {
    fn name(&self) -> &str {
        "zai"
    }

    async fn list_models(&self) -> Result<Vec<ModelInfo>> {
        Ok(vec![])
    }

    async fn complete(&self, _: CompletionRequest) -> Result<CompletionResponse> {
        anyhow::bail!("expected streaming")
    }

    async fn complete_stream(
        &self,
        request: CompletionRequest,
    ) -> Result<BoxStream<'static, StreamChunk>> {
        let mut limits = self.0.lock().unwrap();
        let call = limits.len();
        assert!(call < 4, "unbounded recovery");
        let completion_tokens = request.max_tokens.unwrap();
        limits.push(completion_tokens);
        let mut chunks = vec![StreamChunk::Thinking("private".into())];
        if call == 0 {
            chunks.push(StreamChunk::ToolCallStart {
                id: "a".into(),
                name: "rg".into(),
            });
            chunks.push(StreamChunk::ToolCallDelta {
                id: "a".into(),
                arguments_delta: r#"{"path":"#.into(),
            });
            chunks.push(StreamChunk::ToolCallEnd { id: "a".into() });
        }
        chunks.push(StreamChunk::FinishReason(FinishReason::Length));
        chunks.push(StreamChunk::Done {
            usage: Some(Usage {
                completion_tokens,
                ..Usage::default()
            }),
        });
        Ok(Box::pin(stream::iter(chunks)))
    }
}
