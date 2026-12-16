//! Default model catalog for the first-party OpenAI provider.

use codetether_provider_core::ModelInfo;

/// Curated first-party OpenAI models, newest first.
///
/// Used on its own when the live list is unavailable, and as the ordered
/// catalog that a live `/models` reply filters.
pub(super) fn openai_default_models() -> Vec<ModelInfo> {
    vec![
        model(
            "gpt-6.3-astra",
            "GPT-6.3 Astra",
            272_000,
            128_000,
            None,
            None,
        ),
        model("gpt-4o", "GPT-4o", 128_000, 16_384, Some(2.5), Some(10.0)),
        model(
            "gpt-4o-mini",
            "GPT-4o Mini",
            128_000,
            16_384,
            Some(0.15),
            Some(0.6),
        ),
        model("o1", "o1", 200_000, 100_000, Some(15.0), Some(60.0)),
    ]
}

fn model(
    id: &str,
    name: &str,
    context_window: usize,
    max_output: usize,
    input_cost: Option<f64>,
    output_cost: Option<f64>,
) -> ModelInfo {
    ModelInfo {
        id: id.to_string(),
        name: name.to_string(),
        provider: "openai".to_string(),
        context_window,
        max_output_tokens: Some(max_output),
        supports_vision: true,
        supports_tools: true,
        supports_streaming: true,
        input_cost_per_million: input_cost,
        output_cost_per_million: output_cost,
    }
}
