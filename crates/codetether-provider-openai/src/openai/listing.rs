//! Discover provider models with a static fallback catalog.

use super::*;
impl OpenAIProvider {
    pub(super) async fn list_provider_models(&self) -> Result<Vec<ModelInfo>> {
        if self.provider_name == "groq" {
            return Ok(self.groq_model_limits().await.unwrap_or_default().to_vec());
        }
        if self.is_lmstudio() {
            return self.lmstudio_models().await;
        }
        if self.is_qwen4() {
            let discovered = self.qwen4_discovered_models().await;
            if !discovered.is_empty() {
                return Ok(discovered);
            }
            return Ok(self.provider_default_models());
        }
        // For non-OpenAI providers, return provider-specific model defaults.
        // Note: async-openai 0.32 does not expose a stable models list API across
        // all OpenAI-compatible endpoints.
        if self.provider_name != "openai" {
            let discovered = self.discover_models_from_api().await;
            if !discovered.is_empty() {
                return Ok(discovered);
            }
            return Ok(self.provider_default_models());
        }

        // First-party OpenAI: the key decides which curated models exist.
        if let Some(listed) = self.first_party_models().await {
            return Ok(listed);
        }
        Ok(openai_models::openai_default_models())
    }
}
