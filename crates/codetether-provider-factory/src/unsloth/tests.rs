//! Unsloth Studio identity, URL validation, and required credentials at the factory boundary.

use codetether_provider_core::model_identity::resolve;
use codetether_provider_openai::{normalize_unsloth_base_url, unsloth_health_url};
use codetether_secrets::ProviderSecrets;

#[test]
fn unsloth_dispatch_requires_base_url_and_normalizes_aliases() {
    let missing_url = ProviderSecrets {
        api_key: Some("fixture-key".into()),
        ..Default::default()
    };
    assert!(super::dispatch("fixture-key", &missing_url).is_none());

    let secrets = ProviderSecrets {
        api_key: Some("fixture-key".into()),
        base_url: Some("https://studio.example.ts.net".into()),
        ..Default::default()
    };
    for alias in ["unsloth", "unsloth-studio", "remote-llm", "remote_llm"] {
        let provider = super::dispatch("fixture-key", &secrets)
            .unwrap_or_else(|| panic!("expected provider for alias {alias}"));
        assert_eq!(provider.name(), "unsloth");
    }
    assert_eq!(
        resolve("unsloth", "unsloth/gemma-4-26b"),
        "unsloth/gemma-4-26b"
    );
}

#[test]
fn unsloth_rejects_empty_credentials_or_invalid_urls() {
    for key in ["", "   ", "\n"] {
        assert!(super::provider(key, Some("https://studio.example.ts.net/v1")).is_err());
    }
    for url in [None, Some(""), Some("   "), Some("ftp://host/v1"), Some("https://")] {
        assert!(super::provider("fixture-key", url).is_err());
    }
}

#[test]
fn unsloth_url_normalization_handles_root_health_and_leaf_paths() {
    assert_eq!(
        normalize_unsloth_base_url("https://studio.example.ts.net/").unwrap(),
        "https://studio.example.ts.net/v1"
    );
    assert_eq!(
        normalize_unsloth_base_url("https://studio.example.ts.net/api/health").unwrap(),
        "https://studio.example.ts.net/v1"
    );
    assert_eq!(
        normalize_unsloth_base_url("https://studio.example.ts.net/v1/chat/completions").unwrap(),
        "https://studio.example.ts.net/v1"
    );
    assert_eq!(
        normalize_unsloth_base_url("https://studio.example.ts.net/p/run-1/v1").unwrap(),
        "https://studio.example.ts.net/p/run-1/v1"
    );
    assert_eq!(
        unsloth_health_url("https://studio.example.ts.net/v1"),
        "https://studio.example.ts.net/api/health"
    );
}
