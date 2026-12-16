//! Open a DeepSeek chat completion without buffering its response.
use super::map_error::map_error;
use crate::{DeepSeekProvider, request, response};
use anyhow::{Context, Result};
use codetether_provider_core::{CompletionRequest, StreamChunk};
use futures::stream::BoxStream;

impl DeepSeekProvider {
    pub(crate) async fn open_stream(
        &self,
        req: CompletionRequest,
    ) -> Result<BoxStream<'static, StreamChunk>> {
        let body = request::build(&req);
        let resp = self
            .client
            .post(format!(
                "{}/chat/completions",
                self.base_url.trim_end_matches('/')
            ))
            .bearer_auth(&self.api_key)
            .header(reqwest::header::ACCEPT, "text/event-stream")
            .json(&body)
            .send()
            .await
            .context("DeepSeek request failed")?;

        let status = resp.status();
        if !status.is_success() {
            let text = resp.text().await.context("Failed to read DeepSeek error")?;
            return Err(map_error(status.as_u16(), &text));
        }
        Ok(response::decode(resp.bytes_stream()))
    }
}
