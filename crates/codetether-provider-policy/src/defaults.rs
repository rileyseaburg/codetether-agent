//! Default model selection per provider.
//!
//! When a session has no explicit model configured we fall back to a
//! sensible default for the chosen provider. These defaults only apply when
//! the caller has not set an explicit model. For `openai-codex` and `openai` the newest
//! model the backend is known to offer comes first; the previous default
//! applies when the backend does not offer it.

use codetether_provider_core::codex::model_policy::preferred_model as preferred_codex_model;
use codetether_provider_core::openai_model_catalog::preferred_model as preferred_openai_model;

/// Return the default model ID for a given provider name.
/// # Arguments
/// * `provider` - Selected provider identifier.
/// # Returns
/// The newest backend-offered model for Codex and OpenAI, otherwise the
/// established default, honoring local CUDA environment overrides.
/// # Examples
/// ```
/// assert_eq!(codetether_provider_policy::default_model_for_provider("openai"), "gpt-4o");
/// assert_eq!(
///     codetether_provider_policy::default_model_for_provider("openai-codex"),
///     "gpt-6.3-astra"
/// );
/// ```
pub fn default_model_for_provider(provider: &str) -> String {
    match provider {
        "moonshotai" => "kimi-k2.5".to_string(),
        "anthropic" => "claude-sonnet-4-20250514".to_string(),
        "minimax" => "MiniMax-M3".to_string(),
        "openai" => preferred_openai_model().unwrap_or("gpt-4o").to_string(),
        "openai-codex" => preferred_codex_model().unwrap_or("gpt-5.5").to_string(),
        "google" => "gemini-2.5-pro".to_string(),
        "local_cuda" => std::env::var("LOCAL_CUDA_MODEL")
            .or_else(|_| std::env::var("CODETETHER_LOCAL_CUDA_MODEL"))
            .unwrap_or_else(|_| "qwen3.5-9b".to_string()),
        "zhipuai" | "zai" | "zai-api" => "glm-5".to_string(),
        // OpenRouter uses model IDs like "z-ai/glm-5".
        "openrouter" => "z-ai/glm-5".to_string(),
        "novita" => "qwen/qwen3.5-35b-a3b".to_string(),
        "github-copilot" | "github-copilot-enterprise" => "gpt-5-mini".to_string(),
        "unsloth" | "unsloth-studio" | "remote-llm" | "remote_llm" => "default".to_string(),
        "qwen4" | "qwen4-local" | "qwen4_local" | "local-qwen4" | "local_qwen4" => {
            std::env::var("QWEN4_MODEL")
                .or_else(|_| std::env::var("CODETETHER_QWEN4_MODEL"))
                .ok()
                .map(|v| v.trim().to_string())
                .filter(|v| !v.is_empty())
                .unwrap_or_else(|| "qwen4-35b".to_string())
        }
        "human-relay" => "human-relay".to_string(),
        _ => "gpt-4o".to_string(),
    }
}
