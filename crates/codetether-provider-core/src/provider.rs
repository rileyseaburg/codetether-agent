//! The [`Provider`] trait and [`ModelInfo`] struct.
//!
//! Every AI backend (OpenAI, Anthropic, Bedrock, etc.) implements [`Provider`]
//! so the a host registry can dispatch requests
//! uniformly.
//!
//! # Examples
//!
//! ```rust
//! use codetether_provider_core::{FinishReason, ModelInfo};
//!
//! let info = ModelInfo {
//!     id: "gpt-4o".into(),
//!     name: "GPT-4o".into(),
//!     provider: "openai".into(),
//!     context_window: 128_000,
//!     max_output_tokens: Some(16_384),
//!     supports_vision: true,
//!     supports_tools: true,
//!     supports_streaming: true,
//!     input_cost_per_million: Some(2.5),
//!     output_cost_per_million: Some(10.0),
//! };
//! assert!(info.supports_vision);
//! ```

use anyhow::Result;
use async_trait::async_trait;

use crate::model_identity as routing_identity;

use crate::ModelInfo;

use crate::{
    CompletionRequest, CompletionResponse, EmbeddingRequest, EmbeddingResponse, StreamChunk,
};

/// Common interface implemented by local and remote AI providers.
///
/// # Implementors
/// Backends supply model discovery, completion, and streaming. Scoped calls and
/// optional embedding support inherit defaults unless the backend overrides them.
#[async_trait]
pub trait Provider: Send + Sync {
    /// Returns the model identifier selected by this adapter for a request.
    fn resolved_model_identity(&self, model: &str) -> String {
        routing_identity::resolve(self.name(), model)
    }
    /// Provider identifier (e.g. `"openai"`, `"bedrock"`).
    ///
    /// # Examples
    ///
    /// ```rust,no_run
    /// # use codetether_provider_core::Provider;
    /// # fn demo(p: &dyn Provider) {
    /// assert!(!p.name().is_empty());
    /// # }
    /// ```
    fn name(&self) -> &str;

    /// List models available under this provider.
    ///
    /// # Examples
    ///
    /// ```rust,no_run
    /// # use codetether_provider_core::Provider;
    /// # async fn demo(p: &dyn Provider) {
    /// let models = p.list_models().await.unwrap();
    /// assert!(!models.is_empty());
    /// # }
    /// ```
    async fn list_models(&self) -> Result<Vec<ModelInfo>>;

    /// Generate a single completion.
    ///
    /// # Examples
    ///
    /// ```rust,no_run
    /// # use codetether_provider_core::{Provider, CompletionRequest};
    /// # async fn demo(p: &dyn Provider, req: CompletionRequest) {
    /// let resp = p.complete(req).await.unwrap();
    /// # }
    /// ```
    async fn complete(&self, request: CompletionRequest) -> Result<CompletionResponse>;

    /// Generate a completion with transport state isolated to one session.
    ///
    /// # Arguments
    ///
    /// * `request` — Model, messages, tools, and sampling configuration.
    /// * `_session_id` — Stable conversation identifier used for isolation.
    ///
    /// # Returns
    ///
    /// The completed response, or a provider error.
    async fn complete_scoped(
        &self,
        request: CompletionRequest,
        _session_id: &str,
    ) -> Result<CompletionResponse> {
        self.complete(request).await
    }

    /// Generate a streaming completion.
    ///
    /// # Examples
    ///
    /// ```rust,no_run
    /// # use codetether_provider_core::{Provider, CompletionRequest};
    /// # async fn demo(p: &dyn Provider, req: CompletionRequest) {
    /// let stream = p.complete_stream(req).await.unwrap();
    /// # }
    /// ```
    async fn complete_stream(
        &self,
        request: CompletionRequest,
    ) -> Result<futures::stream::BoxStream<'static, StreamChunk>>;

    /// Stream with connection health and pooling isolated to one session.
    ///
    /// # Arguments
    ///
    /// * `request` — Model, messages, tools, and sampling configuration.
    /// * `_session_id` — Stable conversation identifier used for isolation.
    ///
    /// # Returns
    ///
    /// A stream of response chunks, or a provider error.
    async fn complete_stream_scoped(
        &self,
        request: CompletionRequest,
        _session_id: &str,
    ) -> Result<futures::stream::BoxStream<'static, StreamChunk>> {
        self.complete_stream(request).await
    }

    /// Start one logical turn's stream-recovery scope.
    fn begin_stream_recovery(&self, _session_id: &str) {}

    /// Switch to a fallback transport after stream retries are exhausted.
    fn try_stream_fallback(&self, _request: &CompletionRequest, _session_id: &str) -> bool {
        false
    }

    /// Whether a reasoning-only assistant message can be replayed in the
    /// provider's native hidden-content field without exposing it as text.
    /// Adapters that need visible content or signed blocks can decline.
    /// # Examples
    /// ```
    /// # fn supported(p: &dyn codetether_provider_core::Provider) -> bool {
    /// p.supports_reasoning_replay()
    /// # }
    /// ```
    fn supports_reasoning_replay(&self) -> bool {
        false
    }

    /// Whether streaming preserves structured output such as tool calls.
    fn supports_structured_streaming(&self) -> bool {
        true
    }

    /// Generate embeddings (optional; default returns an error).
    async fn embed(&self, _request: EmbeddingRequest) -> Result<EmbeddingResponse> {
        anyhow::bail!("Provider '{}' does not support embeddings", self.name())
    }
}
