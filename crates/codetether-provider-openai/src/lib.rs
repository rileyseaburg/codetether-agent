//! OpenAI-compatible provider transport with shared protocol types.
//!
//! Construct `OpenAIProvider` for OpenAI or an API-compatible endpoint and use
//! it through `codetether_provider_core::Provider`.

mod openai;
pub use openai::qwen4::{
    QWEN4_DEFAULT_BASE_URL, QWEN4_DEFAULT_CONTEXT_WINDOW, QWEN4_DEFAULT_MODEL, QWEN4_PROVIDER_NAME,
    is_qwen4_provider, normalize_qwen4_base_url, qwen4_health_url, with_qwen4_thinking,
};
pub use openai::unsloth::{
    UNSLOTH_PROVIDER_NAME, is_unsloth_provider, normalize_unsloth_base_url, unsloth_health_url,
};
pub use openai::{OpenAIProvider, alias};

/// Official Groq OpenAI-compatible inference and model-discovery API root.
pub const GROQ_BASE_URL: &str = "https://api.groq.com/openai/v1";

#[cfg(test)]
mod network_tests;
