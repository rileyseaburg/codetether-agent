//! Selector metadata for GPT-6.3 Astra.
//!
//! OpenAI added `gpt-6.3-astra` to the Codex model catalogs in
//! openai/codex@219674a394f68f29af6b2a10225c5bd176c9b74c (first released in
//! rust-v0.177.3): a 272,000-token working context window (872,000 maximum),
//! text, image, and audio input, and `supported_in_api: true`. That catalog
//! publishes no per-token price, so the cost fields stay unknown.

use crate::ModelInfo;

const CONTEXT_WINDOW: usize = 272_000;
const MAX_OUTPUT_TOKENS: usize = 128_000;

/// Build selector metadata for a GPT-6.3 Astra service-tier alias.
///
/// # Arguments
///
/// * `id` — Wire model ID, such as `gpt-6.3-astra`.
/// * `name` — Human-readable selector label.
///
/// # Returns
///
/// Model capabilities with unpublished per-token pricing left as `None`.
///
/// # Examples
///
/// ```
/// let model = codetether_provider_core::codex::model_policy::astra_63_info(
///     "gpt-6.3-astra",
///     "GPT-6.3 Astra",
/// );
/// assert_eq!(model.context_window, 272_000);
/// assert_eq!(model.max_output_tokens, Some(128_000));
/// assert_eq!(model.input_cost_per_million, None);
/// ```
pub fn info(id: &str, name: &str) -> ModelInfo {
    ModelInfo {
        id: id.to_string(),
        name: name.to_string(),
        provider: "openai-codex".to_string(),
        context_window: CONTEXT_WINDOW,
        max_output_tokens: Some(MAX_OUTPUT_TOKENS),
        supports_vision: true,
        supports_tools: true,
        supports_streaming: true,
        input_cost_per_million: None,
        output_cost_per_million: None,
    }
}
