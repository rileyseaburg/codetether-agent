//! Keyless Roo-style `HumanRelayProvider` implementation.

mod impl_provider;
mod stream;

use codetether_provider_core::ModelInfo;

/// Provider identifier registered in the TUI [`crate::provider::ProviderRegistry`].
pub const PROVIDER_NAME: &str = "human-relay";

/// LLM provider backed by human clipboard copy/paste to ChatGPT or any Web AI.
///
/// # Examples
/// ```rust
/// use codetether_agent::tui::human_relay::HumanRelayProvider;
/// use codetether_provider_core::Provider;
/// let provider = HumanRelayProvider::new();
/// assert_eq!(provider.name(), "human-relay");
/// ```
#[derive(Debug, Clone, Default)]
pub struct HumanRelayProvider;

impl HumanRelayProvider {
    /// Construct a keyless Human Relay provider.
    pub fn new() -> Self {
        Self
    }
}

pub(super) fn catalog_models() -> Vec<ModelInfo> {
    [
        ("human-relay", "Human Relay (Copy/Paste to Web AI)"),
        ("chatgpt", "Human Relay — ChatGPT Web"),
        ("claude-web", "Human Relay — Claude Web"),
    ]
    .into_iter()
    .map(|(id, name)| ModelInfo {
        id: id.into(),
        name: name.into(),
        provider: PROVIDER_NAME.into(),
        context_window: 128_000,
        max_output_tokens: Some(16_384),
        supports_vision: false,
        supports_tools: true,
        supports_streaming: true,
        input_cost_per_million: Some(0.0),
        output_cost_per_million: Some(0.0),
    })
    .collect()
}
