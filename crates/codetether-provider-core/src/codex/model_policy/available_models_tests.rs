//! Selector-list coverage for the offline Codex catalog.

use super::{available_models, model_catalog};

fn ids(chatgpt_backend: bool) -> Vec<String> {
    available_models(chatgpt_backend)
        .into_iter()
        .map(|model| model.id)
        .collect()
}

#[test]
fn chatgpt_listing_matches_seed_order_with_gpt_6_3_astra_first() {
    let ids = ids(true);
    assert_eq!(ids, model_catalog::chatgpt_models());
    assert_eq!(
        ids[..2],
        ["gpt-6.3-astra", "gpt-6.3-astra-fast"],
        "GPT-6.3 Astra leads the selector order"
    );
    let astra_63 = ids.iter().position(|id| id == "gpt-6.3-astra").unwrap();
    let astra_6 = ids.iter().position(|id| id == "gpt-6-astra").unwrap();
    assert!(astra_63 < astra_6, "newest Astra ranks before GPT-6 Astra");
}

#[test]
fn api_key_listing_offers_gpt_6_3_astra_and_keeps_hidden_models_hidden() {
    let ids = ids(false);
    assert!(ids.contains(&"gpt-6.3-astra".to_string()));
    assert!(ids.contains(&"gpt-6.3-astra-fast".to_string()));
    for hidden in ["gpt-5.5", "gpt-reserve", "codex-auto-review"] {
        assert!(
            !ids.contains(&hidden.to_string()),
            "{hidden} must stay hidden"
        );
    }
}

#[test]
fn gpt_6_3_astra_metadata_matches_the_bundled_upstream_catalog() {
    let model = available_models(false)
        .into_iter()
        .find(|model| model.id == "gpt-6.3-astra")
        .expect("gpt-6.3-astra is listed");
    assert_eq!(model.name, "GPT-6.3 Astra");
    assert_eq!(model.provider, "openai-codex");
    assert_eq!(model.context_window, 272_000);
    assert_eq!(model.max_output_tokens, Some(128_000));
    assert!(model.supports_vision);
    assert!(model.supports_tools);
    assert!(model.supports_streaming);
    assert_eq!(model.input_cost_per_million, None);
    assert_eq!(model.output_cost_per_million, None);
}
