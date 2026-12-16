//! Original default-model regression cases.

use crate::default_model_for_provider;

#[test]
fn openai_defaults_to_gpt4o() {
    assert_eq!(default_model_for_provider("openai"), "gpt-4o");
}

#[test]
fn openai_codex_defaults_to_gpt_6_3_astra_when_offline_catalog_applies() {
    assert_eq!(default_model_for_provider("openai-codex"), "gpt-6.3-astra");
}

#[test]
fn unknown_provider_defaults_to_gpt4o() {
    assert_eq!(default_model_for_provider("does-not-exist"), "gpt-4o");
}

#[test]
fn zhipuai_aliases_resolve_to_glm() {
    assert_eq!(default_model_for_provider("zai"), "glm-5");
    assert_eq!(default_model_for_provider("zhipuai"), "glm-5");
    assert_eq!(default_model_for_provider("zai-api"), "glm-5");
}

#[test]
fn novita_default_uses_canonical_model_id() {
    assert_eq!(default_model_for_provider("novita"), "qwen/qwen3.5-35b-a3b");
}

#[test]
fn unsloth_aliases_default_to_active_model() {
    for provider in ["unsloth", "unsloth-studio", "remote-llm", "remote_llm"] {
        assert_eq!(default_model_for_provider(provider), "default");
    }
}

#[test]
fn qwen4_aliases_default_to_qwen4_35b() {
    for provider in [
        "qwen4",
        "qwen4-local",
        "qwen4_local",
        "local-qwen4",
        "local_qwen4",
    ] {
        assert_eq!(default_model_for_provider(provider), "qwen4-35b");
    }
}
