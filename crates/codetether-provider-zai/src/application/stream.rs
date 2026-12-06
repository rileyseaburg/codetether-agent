//! Prepare and delegate an application stream request.
use super::ZaiProvider;
use crate::thinking::{should_preserve_reasoning_for_request, thinking_config_for_request};
use crate::{CompletionRequest, StreamChunk, stream_request};
use anyhow::Result;
impl ZaiProvider {
    pub(super) async fn stream_request(
        &self,
        request: CompletionRequest,
    ) -> Result<futures::stream::BoxStream<'static, StreamChunk>> {
        // Replay unmodified historical reasoning_content when preserved /
        // interleaved thinking is enabled for this request.
        let include_reasoning = should_preserve_reasoning_for_request(&request);
        let messages = Self::convert_messages(&request.messages, include_reasoning);
        let tools = Self::convert_tools(&request.tools);
        let body = stream_request::build_body(
            &request,
            messages,
            tools,
            thinking_config_for_request(&request),
            Self::model_supports_tool_stream(&request.model),
        );

        tracing::debug!(model = %request.model, "Z.AI streaming request");

        crate::streaming::complete_application(&self.client, &self.api_key, &self.base_url, &body)
            .await
    }
}
