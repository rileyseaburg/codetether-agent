//! Worker default-model regressions.
use super::default_model_for_provider;

#[test]
fn openai_codex_defaults_to_gpt_6_3_astra_when_offline_catalog_applies() {
    for provider in ["openai-codex", "codex", "chatgpt"] {
        for tier in [None, Some("fast"), Some("heavy")] {
            assert_eq!(
                default_model_for_provider(provider, tier),
                "gpt-6.3-astra",
                "{provider} {tier:?}"
            );
        }
    }
}

fn listed(ids: &[&str]) -> Vec<String> {
    ids.iter().map(|id| id.to_string()).collect()
}

#[test]
fn openai_default_follows_the_first_party_listing() {
    use codetether_provider_core::openai_model_catalog::{preferred_model, store};
    assert_eq!(preferred_model(), None);
    assert_eq!(default_model_for_provider("openai", None), "o3");
    store(listed(&[
        "text-embedding-3-small",
        "gpt-6.3-astra",
        "gpt-4o",
    ]));
    assert_eq!(
        default_model_for_provider("openai", Some("fast")),
        "gpt-6.3-astra"
    );
    store(listed(&["gpt-4o", "o1"]));
    assert_eq!(default_model_for_provider("openai", None), "o3");
}
