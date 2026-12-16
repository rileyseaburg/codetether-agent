//! Default model selection helpers for worker-run tasks.
//!
//! These defaults prefer the newest Codex model the backend offers (GPT-6.3
//! Astra, else GPT-5.5) when the Codex provider is available,
//! with provider-specific fallbacks for explicitly selected providers.
//!
//! # Examples
//!
//! ```ignore
//! let model = default_model_for_provider("openai-codex", None);
//! assert_eq!(model, "gpt-6.3-astra");
//! ```

/// Returns the default model identifier for a provider and model tier.
///
/// The returned value is tuned toward the newest Codex model before broader
/// provider-specific fallbacks.
///
/// # Examples
///
/// ```ignore
/// let model = default_model_for_provider("minimax", Some("fast"));
/// assert!(model.starts_with("MiniMax-"));
/// ```
use codetether_provider_core::codex::model_policy::preferred_model as preferred_codex_model;
use codetether_provider_core::openai_model_catalog::preferred_model as preferred_openai_model;

pub fn default_model_for_provider(provider: &str, model_tier: Option<&str>) -> String {
    match (provider, model_tier.unwrap_or("balanced")) {
        ("openai-codex" | "codex" | "chatgpt", _) => {
            preferred_codex_model().unwrap_or("gpt-5.5").to_string()
        }
        ("zhipuai" | "zai" | "zai-api", _) => "glm-5.1".to_string(),
        ("openrouter", _) => "z-ai/glm-5".to_string(),
        ("minimax-credits", _) => "MiniMax-M2.5-highspeed".to_string(),
        ("minimax", "fast" | "quick") => "MiniMax-M2.5-highspeed".to_string(),
        ("minimax", _) => "MiniMax-M2.5".to_string(),
        ("moonshotai", _) => "kimi-k2.5".to_string(),
        ("anthropic", _) => "claude-sonnet-4-20250514".to_string(),
        ("openai", _) => preferred_openai_model().unwrap_or("o3").to_string(),
        ("google", "fast" | "quick") => "gemini-2.5-flash".to_string(),
        ("google", _) => "gemini-2.5-pro".to_string(),
        ("bedrock", "heavy" | "deep") => "us.anthropic.claude-sonnet-4-20250514-v1:0".to_string(),
        ("bedrock", _) => "amazon.nova-lite-v1:0".to_string(),
        _ => "glm-5.1".to_string(),
    }
}

#[cfg(test)]
#[path = "model_defaults_tests.rs"]
mod tests;
