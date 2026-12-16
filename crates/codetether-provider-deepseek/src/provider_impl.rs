//! Provider trait implementation for DeepSeek.

use anyhow::Result;
use async_trait::async_trait;
use futures::stream::BoxStream;

use codetether_provider_core::{
    CompletionRequest, CompletionResponse, ModelInfo, Provider, StreamChunk,
};

use super::DeepSeekProvider;

#[async_trait]
impl Provider for DeepSeekProvider {
    fn supports_reasoning_replay(&self) -> bool {
        true
    }

    fn name(&self) -> &str {
        "deepseek"
    }

    async fn list_models(&self) -> Result<Vec<ModelInfo>> {
        Ok(self.available_models())
    }

    async fn complete(&self, request: CompletionRequest) -> Result<CompletionResponse> {
        let stream = self.complete_stream(request).await?;
        codetether_stream_drain::collect_stream_completion_with_events::<()>(stream, None).await
    }

    async fn complete_stream(
        &self,
        request: CompletionRequest,
    ) -> Result<BoxStream<'static, StreamChunk>> {
        self.open_stream(request).await
    }
}
