//! GPT-6.3 Astra context limits (bundled catalog: 272k window, 872k maximum).

use super::context_window_for_model;
use super::limits_million::has_million_token_context;

#[test]
fn gpt_6_3_astra_uses_its_bundled_context_window() {
    for model in [
        "gpt-6.3-astra",
        "openai/gpt-6.3-astra",
        "GPT-6.3-Astra",
        "openai-codex/gpt-6.3-astra-fast:high",
    ] {
        assert_eq!(context_window_for_model(model), 272_000, "{model}");
    }
}

#[test]
fn gpt_6_3_astra_is_not_a_million_token_model() {
    assert!(!has_million_token_context("gpt-6.3-astra"));
    assert!(has_million_token_context("gpt-6-astra"));
}
