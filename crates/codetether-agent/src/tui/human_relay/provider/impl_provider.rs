//! `Provider` trait implementation for [`HumanRelayProvider`].

use super::{
    super::{prompt::build_prompts, runtime},
    HumanRelayProvider, PROVIDER_NAME, catalog_models, stream,
};
use anyhow::Result;
use async_trait::async_trait;
use codetether_provider_core::{
    CompletionRequest, CompletionResponse, ContentPart, FinishReason, Message, ModelInfo, Provider,
    Role, StreamChunk, Usage,
};
use codetether_tool_call_parser::normalize_textual_tool_calls;
use futures::StreamExt as _;

#[async_trait]
impl Provider for HumanRelayProvider {
    fn name(&self) -> &str {
        PROVIDER_NAME
    }

    async fn list_models(&self) -> Result<Vec<ModelInfo>> {
        Ok(catalog_models())
    }

    async fn complete(&self, request: CompletionRequest) -> Result<CompletionResponse> {
        let prompts = build_prompts(&request.messages, &request.tools)?;
        let prompt_tokens = prompts.delta_prompt.len().div_ceil(4);
        let raw = runtime::ask(prompts.delta_prompt, prompts.full_prompt).await?;
        let completion_tokens = raw.len().div_ceil(4);
        let initial = CompletionResponse {
            message: Message {
                role: Role::Assistant,
                content: vec![ContentPart::Text { text: raw }],
            },
            usage: Usage {
                prompt_tokens,
                completion_tokens,
                total_tokens: prompt_tokens + completion_tokens,
                ..Usage::default()
            },
            finish_reason: FinishReason::Stop,
        };
        Ok(normalize_textual_tool_calls(initial, &request.tools))
    }

    async fn complete_stream(
        &self,
        request: CompletionRequest,
    ) -> Result<futures::stream::BoxStream<'static, StreamChunk>> {
        let response = self.complete(request).await?;
        let chunks = stream::from_response(response);
        Ok(futures::stream::iter(chunks).boxed())
    }
}
