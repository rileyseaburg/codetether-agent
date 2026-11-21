//! `Provider` trait implementation for `GeminiCliProvider`.
use crate::{GeminiCliProvider, catalog, headers, request, response, stream};
use anyhow::{Context, Result};
use async_trait::async_trait;
use codetether_provider_core::{
    CompletionRequest, CompletionResponse, ModelInfo, Provider, StreamChunk,
};
use futures::stream::BoxStream;
use uuid::Uuid;

#[async_trait]
impl Provider for GeminiCliProvider {
    fn name(&self) -> &str {
        "gemini-cli"
    }

    async fn list_models(&self) -> Result<Vec<ModelInfo>> {
        match crate::discovery::fetch_available_models(self).await {
            Ok(models) => Ok(models),
            Err(err) => {
                tracing::debug!(error = %err, "Falling back to static gemini-cli model catalog");
                Ok(catalog::models())
            }
        }
    }

    async fn complete(&self, req: CompletionRequest) -> Result<CompletionResponse> {
        let token = self.valid_access_token().await?;
        let user_data = self.ensure_user_data(&token, &req.model).await?;
        let hdrs = headers::build_headers(&token, &req.model)?;
        let prompt_id = Uuid::new_v4().to_string();
        let body = request::build_body(
            &req,
            &prompt_id,
            Some(&user_data.project_id),
            Some(&self.session_id),
        );
        let url = self.method_url("generateContent");
        let resp = self
            .client
            .post(&url)
            .headers(hdrs)
            .json(&body)
            .send()
            .await
            .context("Failed to send Gemini CLI generateContent request")?;
        let status = resp.status();
        let text = resp.text().await.unwrap_or_default();
        if !status.is_success() {
            anyhow::bail!("Gemini CLI API error ({status}): {text}");
        }
        response::parse_str(&text)
    }

    async fn complete_stream(
        &self,
        req: CompletionRequest,
    ) -> Result<BoxStream<'static, StreamChunk>> {
        stream::complete_stream(self, req).await
    }
}
