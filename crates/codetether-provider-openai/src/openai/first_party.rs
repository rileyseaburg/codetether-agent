//! First-party OpenAI listing: the live `/models` reply only filters the curated catalog.
//!
//! `GET /v1/models` mixes chat models with embeddings, audio, and image
//! models, so the reply never replaces the curated catalog. Pickers keep the
//! curated set, newest first, while a model the key cannot use disappears.

use super::*;

impl OpenAIProvider {
    /// Curated models the API lists for the configured key, in curated order.
    ///
    /// Returns `None` without a network call when no API key is configured,
    /// and when the live listing is unavailable or lists no curated model, so
    /// callers keep the full curated catalog.
    pub(super) async fn first_party_models(&self) -> Option<Vec<ModelInfo>> {
        self.api_key.as_ref()?;
        let live = self.discover_models_from_api().await;
        if live.is_empty() {
            return None;
        }
        let ids = live.iter().map(|model| model.id.clone()).collect();
        codetether_provider_core::openai_model_catalog::store(ids);
        let listed: Vec<ModelInfo> = openai_models::openai_default_models()
            .into_iter()
            .filter(|model| live.iter().any(|entry| entry.id == model.id))
            .collect();
        (!listed.is_empty()).then_some(listed)
    }
}
