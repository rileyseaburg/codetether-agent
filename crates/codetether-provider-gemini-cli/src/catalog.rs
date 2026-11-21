//! Model catalog supported by `google-gemini/gemini-cli`.
use codetether_provider_core::ModelInfo;

const MODELS: &[(&str, &str, usize, usize)] = &[
    ("gemini-2.5-pro", "Gemini 2.5 Pro (CLI)", 1_048_576, 65_536),
    (
        "gemini-2.5-flash",
        "Gemini 2.5 Flash (CLI)",
        1_048_576,
        65_536,
    ),
    (
        "gemini-2.5-flash-lite",
        "Gemini 2.5 Flash-Lite (CLI)",
        1_048_576,
        65_536,
    ),
    (
        "gemini-3-pro-preview",
        "Gemini 3 Pro Preview (CLI)",
        1_048_576,
        65_536,
    ),
    (
        "gemini-3.1-pro-preview",
        "Gemini 3.1 Pro Preview (CLI)",
        1_048_576,
        65_536,
    ),
    (
        "gemini-3-flash-preview",
        "Gemini 3 Flash Preview (CLI)",
        1_048_576,
        65_536,
    ),
    (
        "gemini-3.5-flash",
        "Gemini 3.5 Flash (CLI)",
        1_048_576,
        65_536,
    ),
    (
        "gemini-3.1-flash-lite",
        "Gemini 3.1 Flash-Lite (CLI)",
        1_048_576,
        65_536,
    ),
    (
        "gemini-4-neon-high",
        "Gemini 4 Neon (High)",
        1_048_576,
        65_536,
    ),
    (
        "gemini-4-neon-medium",
        "Gemini 4 Neon (Medium)",
        1_048_576,
        65_536,
    ),
    (
        "gemini-3.8-flash-medium",
        "Gemini 3.8 Flash (Medium)",
        1_048_576,
        65_536,
    ),
];

/// Return the default Gemini CLI model catalog.
///
/// # Examples
/// ```rust
/// let models = codetether_provider_gemini_cli::catalog::models();
/// assert!(models.iter().any(|m| m.id == "gemini-2.5-pro"));
/// ```
pub fn models() -> Vec<ModelInfo> {
    MODELS
        .iter()
        .map(|(id, name, ctx, max_out)| ModelInfo {
            id: (*id).to_string(),
            name: (*name).to_string(),
            provider: "gemini-cli".to_string(),
            context_window: *ctx,
            max_output_tokens: Some(*max_out),
            supports_vision: true,
            supports_tools: true,
            supports_streaming: true,
            input_cost_per_million: Some(0.0),
            output_cost_per_million: Some(0.0),
        })
        .collect()
}
