//! Map native metadata without restricting discovery to known model versions.
use super::wire::Model;
use crate::ModelInfo;

pub(super) fn convert(model: Model, known: &[ModelInfo]) -> Option<ModelInfo> {
    // The existing chat transport cannot serve embedding or prediction models.
    if !model
        .supported_generation_methods
        .iter()
        .any(|m| m == "generateContent")
    {
        return None;
    }
    let id = model.name.strip_prefix("models/").unwrap_or(&model.name);
    if id.is_empty() {
        return None;
    }
    // The API does not advertise tool/vision capabilities or prices. Preserve
    // known hints, using Gemini-family chat defaults for unfamiliar models.
    let mut info = known
        .iter()
        .find(|entry| entry.id == id)
        .cloned()
        .unwrap_or_else(|| ModelInfo {
            id: id.to_string(),
            name: id.to_string(),
            provider: "google".to_string(),
            context_window: model.input_token_limit,
            max_output_tokens: model.output_token_limit,
            supports_vision: id.starts_with("gemini-"),
            supports_tools: id.starts_with("gemini-")
                && !id.contains("image")
                && !id.contains("tts"),
            supports_streaming: false,
            input_cost_per_million: None,
            output_cost_per_million: None,
        });
    if !model.display_name.is_empty() {
        info.name = model.display_name;
    }
    info.context_window = model.input_token_limit;
    info.max_output_tokens = model.output_token_limit;
    Some(info)
}

// Known entries only enrich IDs returned by Google; they never add models to
// a successful live response. New IDs do not inherit another model's prices.
// No model-version allowlist is used here.
