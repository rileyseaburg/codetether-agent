//! Raw-SSE streaming for reasoning-capable OpenAI-compatible providers.
//!
//! Bypasses the typed `async-openai` stream (which drops `reasoning_content`)
//! by parsing `data:` frames directly. Used for providers like Cerebras whose
//! reasoning models can emit reasoning-only turns.

use anyhow::{Context, Result};
use futures::StreamExt;
use serde_json::Value;

use codetether_provider_core::{CompletionRequest, StreamChunk};

use super::OpenAIProvider;
use super::sse_drive::drive;

impl OpenAIProvider {
    /// True for providers whose models stream vendor `reasoning_content`.
    pub(super) fn uses_reasoning_stream(&self) -> bool {
        matches!(self.provider_name.as_str(), "cerebras" | "groq")
            || self.is_lmstudio()
            || self.is_unsloth()
            || self.is_qwen4()
    }

    /// Stream a completion via raw SSE, capturing reasoning content.
    pub(super) async fn reasoning_stream(
        &self,
        request: CompletionRequest,
        body: Value,
    ) -> Result<futures::stream::BoxStream<'static, StreamChunk>> {
        let url = format!("{}/chat/completions", self.api_base.trim_end_matches('/'));
        let mut req = self.http.post(url).json(&body);
        if self.is_qwen4() {
            req = req.timeout(super::qwen4::request_timeout());
        } else if self.is_lmstudio() || self.is_unsloth() {
            // Cold local or self-hosted remote prefill can exceed the default 45-second HTTP budget.
            req = req.timeout(std::time::Duration::from_secs(600));
        }
        if let Some(key) = self.api_key.as_deref().filter(|k| !k.is_empty()) {
            req = req.bearer_auth(key);
        }
        let response = req
            .send()
            .await
            .context("send reasoning stream request")
            .map_err(|err| self.qwen4_restart_hint(err))?;
        let status = response.status();
        if !status.is_success() {
            let text = response.text().await.unwrap_or_default();
            let hint = self.qwen4_loading_hint(status, &text);
            let msg = format!("{} stream error ({status}): {text}{hint}", request.model);
            return Ok(futures::stream::iter(vec![
                StreamChunk::Error(msg),
                StreamChunk::Done { usage: None },
            ])
            .boxed());
        }
        Ok(drive(response.bytes_stream()).boxed())
    }
}
