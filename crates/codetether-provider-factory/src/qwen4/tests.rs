//! Local Qwen4 factory construction, URL normalization, and alias dispatch tests.

use codetether_provider_openai::{
    QWEN4_DEFAULT_BASE_URL, QWEN4_PROVIDER_NAME, normalize_qwen4_base_url, qwen4_health_url,
};
use codetether_secrets::ProviderSecrets;

#[test]
fn qwen4_dispatch_works_without_api_key_or_custom_base_url() {
    let empty = ProviderSecrets::default();
    let provider = super::dispatch(&empty).expect("default local qwen4 provider");
    assert_eq!(provider.name(), QWEN4_PROVIDER_NAME);

    let custom = ProviderSecrets {
        base_url: Some("http://127.0.0.1:58090".into()),
        ..Default::default()
    };
    let provider = super::dispatch(&custom).expect("custom local qwen4 provider");
    assert_eq!(provider.name(), QWEN4_PROVIDER_NAME);
}

#[test]
fn qwen4_rejects_invalid_urls() {
    for url in [Some("ftp://127.0.0.1:58090"), Some("http://"), Some("https://")] {
        assert!(super::provider(None, url).is_err());
    }
    assert!(super::provider(None, Some(QWEN4_DEFAULT_BASE_URL)).is_ok());
}

#[test]
fn qwen4_url_normalization_handles_root_health_and_leaf_paths() {
    assert_eq!(
        normalize_qwen4_base_url("http://127.0.0.1:58090/").unwrap(),
        "http://127.0.0.1:58090/v1"
    );
    assert_eq!(
        normalize_qwen4_base_url("http://127.0.0.1:58090/health").unwrap(),
        "http://127.0.0.1:58090/v1"
    );
    assert_eq!(
        normalize_qwen4_base_url("http://127.0.0.1:58090/v1/chat/completions").unwrap(),
        "http://127.0.0.1:58090/v1"
    );
    assert_eq!(
        qwen4_health_url("http://127.0.0.1:58090/v1"),
        "http://127.0.0.1:58090/health"
    );
}
