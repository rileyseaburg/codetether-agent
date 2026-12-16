//! Bounded deterministic provider for multi-step prompt tests.
use crate::provider::*;
use anyhow::Result;
use async_trait::async_trait;
use futures::stream::{self, BoxStream};
use std::sync::atomic::{AtomicUsize, Ordering};

pub(super) struct Script(
    pub &'static str,
    pub AtomicUsize,
    pub fn(usize, CompletionRequest) -> Vec<StreamChunk>,
);

#[async_trait]
impl Provider for Script {
    fn supports_reasoning_replay(&self) -> bool {
        true
    }

    fn name(&self) -> &str {
        self.0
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
        let i = self.1.fetch_add(1, Ordering::SeqCst);
        assert!(i < 16, "unbounded recovery");
        let mut chunks = (self.2)(i, request);
        if chunks.is_empty() {
            return Ok(Box::pin(stream::unfold((), |_| async {
                tokio::time::sleep(std::time::Duration::from_secs(1)).await;
                Some((StreamChunk::KeepAlive, ()))
            })));
        }
        chunks.push(StreamChunk::Done { usage: None });
        Ok(Box::pin(stream::iter(chunks)))
    }
}
