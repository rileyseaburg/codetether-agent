//! Offline parser, URL, header, and routing tests for Brave Search API backends.
use crate::{
    Backend, SearchFailure, attempt::Attempt, backend_order, brave, fallback, quality, report,
};
use codetether_tool_core::Tool;

#[test]
fn brave_web_parses_results_and_extra_snippets() {
    let body = r#"{
        "type": "search",
        "web": {
            "results": [
                {
                    "title": "<b>Rust</b> Programming Language",
                    "url": "https://www.rust-lang.org/",
                    "description": "A <strong>systems</strong> language &amp; toolchain"
                },
                {
                    "title": "Rust Book",
                    "url": "https://doc.rust-lang.org/book/",
                    "description": "",
                    "extra_snippets": ["Ownership &amp; borrowing.", "Zero-cost abstractions."]
                },
                {
                    "title": "Bad scheme",
                    "url": "ftp://example.com/file",
                    "description": "ignored"
                }
            ]
        }
    }"#;
    let results = brave::parse_web(200, body, 5).unwrap();
    assert_eq!(results.len(), 2);
    assert_eq!(results[0].title, "Rust Programming Language");
    assert_eq!(results[0].url, "https://www.rust-lang.org/");
    assert_eq!(results[0].snippet, "A systems language & toolchain");
    assert_eq!(
        results[1].snippet,
        "Ownership & borrowing. Zero-cost abstractions."
    );
}

#[test]
fn brave_web_handles_empty_errors_and_malformed_payloads() {
    assert!(
        brave::parse_web(200, r#"{"type":"search"}"#, 5)
            .unwrap()
            .is_empty()
    );
    assert!(
        brave::parse_web(200, r#"{"type":"search","web":{"results":[]}}"#, 5)
            .unwrap()
            .is_empty()
    );
    assert!(matches!(
        brave::parse_web(200, r#"{}"#, 5),
        Err(SearchFailure::Malformed(_))
    ));
    assert!(matches!(
        brave::parse_web(200, "<html>error</html>", 5),
        Err(SearchFailure::Malformed(_))
    ));
    assert_eq!(
        brave::parse_web(401, "", 5),
        Err(SearchFailure::Forbidden { status: 401 })
    );
    assert_eq!(
        brave::parse_web(429, "", 5),
        Err(SearchFailure::RateLimited { status: 429 })
    );
    assert_eq!(
        brave::parse_web(402, "", 5),
        Err(SearchFailure::HttpStatus { status: 402 })
    );
}

#[test]
fn brave_llm_context_parses_grounding_and_preserves_code_tokens() {
    let body = r#"{
        "grounding": {
            "generic": [
                {
                    "url": "https://doc.rust-lang.org/std/vec/struct.Vec.html",
                    "title": "Vec in std::vec - Rust",
                    "snippets": [
                        "let v: Vec<String> = Vec::new();",
                        "A contiguous growable array type."
                    ]
                },
                {
                    "url": "https://example.com/fallback",
                    "title": "",
                    "snippets": []
                }
            ]
        },
        "sources": {
            "https://example.com/fallback": {
                "title": "Fallback Title",
                "snippet": "Best matching passage"
            }
        }
    }"#;
    let results = brave::parse_llm_context(200, body, 5).unwrap();
    assert_eq!(results.len(), 2);
    assert_eq!(
        results[0].snippet,
        "let v: Vec<String> = Vec::new();\nA contiguous growable array type."
    );
    assert_eq!(results[1].title, "Fallback Title");
    assert_eq!(results[1].snippet, "Best matching passage");
    assert!(
        brave::parse_llm_context(200, r#"{"grounding":{"generic":[]}}"#, 5)
            .unwrap()
            .is_empty()
    );
    assert!(matches!(
        brave::parse_llm_context(200, r#"{}"#, 5),
        Err(SearchFailure::Malformed(_))
    ));
    assert_eq!(
        brave::parse_llm_context(403, "", 5),
        Err(SearchFailure::Forbidden { status: 403 })
    );
}

#[test]
fn brave_urls_headers_and_backend_order() {
    assert_eq!(
        brave::web_url("https://api.search.brave.com/", "rust async", 50),
        "https://api.search.brave.com/res/v1/web/search?q=rust%20async&count=20"
    );
    assert_eq!(
        brave::llm_context_url(brave::DEFAULT_BASE_URL, "rust async", 5),
        "https://api.search.brave.com/res/v1/llm/context?q=rust%20async&count=5&maximum_number_of_urls=5"
    );
    let headers = brave::headers("BSA-test-token".into());
    assert!(headers.contains(&("accept", "application/json".into())));
    assert!(headers.contains(&("x-subscription-token", "BSA-test-token".into())));
    assert_eq!(
        backend_order(Some("auto"), false, true).unwrap(),
        vec![Backend::Brave, Backend::DuckDuckGo, Backend::Bing]
    );
    assert_eq!(
        backend_order(Some("auto"), true, true).unwrap(),
        vec![
            Backend::SearXng,
            Backend::Brave,
            Backend::DuckDuckGo,
            Backend::Bing,
        ]
    );
    for alias in ["brave", "brave-web", "brave_web"] {
        assert_eq!(
            backend_order(Some(alias), true, false).unwrap(),
            vec![Backend::Brave]
        );
    }
    for alias in [
        "brave-llm-context",
        "brave_llm_context",
        "brave-context",
        "llm-context",
    ] {
        assert_eq!(
            backend_order(Some(alias), true, false).unwrap(),
            vec![Backend::BraveLlmContext]
        );
    }
}

#[tokio::test]
async fn brave_fallback_and_tool_backend_param_validation() {
    let ok_body = r#"{"grounding":{"generic":[{"url":"https://rust-lang.org/","title":"Rust","snippets":["Rust systems language"]}]}}"#;
    let res = fallback::search("rust language", vec![Backend::BraveLlmContext], |b| {
        std::future::ready(Attempt {
            backend: b,
            status: Some(200),
            request_id: Some("req-1".into()),
            outcome: brave::parse_llm_context(200, ok_body, 5)
                .and_then(|r| quality::check("rust language", r)),
        })
    })
    .await;
    assert!(res.success);
    assert_eq!(
        res.metadata["search_evidence"]["backend"],
        "brave_llm_context"
    );
    let invalid = crate::WebSearchTool::new()
        .execute(serde_json::json!({"query": "rust", "backend": "unknown"}))
        .await
        .unwrap();
    assert!(!invalid.success);
    assert_eq!(invalid.metadata["error_code"], "WEBSEARCH_CONFIG_INVALID");
    let failed = report::render(
        "rust",
        &[Attempt {
            backend: Backend::Brave,
            status: Some(429),
            request_id: None,
            outcome: Err(SearchFailure::RateLimited { status: 429 }),
        }],
    );
    assert_eq!(failed.metadata["error_code"], "WEBSEARCH_RATE_LIMITED");
}

#[test]
fn brave_vault_extraction_and_env_fallback_precedence() {
    let mut from_key = codetether_secrets::ProviderSecrets {
        api_key: Some(" BSA-vault-key ".into()),
        base_url: Some("https://proxy.example/brave".into()),
        ..Default::default()
    };
    let extracted = brave::extract_vault(&from_key, None).unwrap();
    assert_eq!(extracted.api_key, "BSA-vault-key");
    assert_eq!(extracted.base_url, "https://proxy.example/brave");
    let overridden = brave::extract_vault(&from_key, Some("https://env.example")).unwrap();
    assert_eq!(overridden.base_url, "https://env.example");

    from_key.api_key = Some("   ".into());
    from_key
        .extra
        .insert("subscription_token".into(), serde_json::json!("BSA-extra"));
    let from_extra = brave::extract_vault(&from_key, None).unwrap();
    assert_eq!(from_extra.api_key, "BSA-extra");

    // Vault always wins over env var; env fallback works only when not hardened.
    let preferred =
        brave::resolve_with(Some(extracted.clone()), Some("BSA-env".into()), None, false).unwrap();
    assert_eq!(preferred.api_key, "BSA-vault-key");
    let env_only = brave::resolve_with(None, Some("BSA-env".into()), None, false).unwrap();
    assert_eq!(env_only.api_key, "BSA-env");
    assert_eq!(env_only.base_url, brave::DEFAULT_BASE_URL);
    assert!(brave::resolve_with(None, Some("BSA-env".into()), None, true).is_none());
    let hardened_vault =
        brave::resolve_with(Some(extracted), Some("BSA-env".into()), None, true).unwrap();
    assert_eq!(hardened_vault.api_key, "BSA-vault-key");

    assert!(brave::env_fallback_disabled_from(Some("1")));
    assert!(brave::env_fallback_disabled_from(Some("TRUE")));
    assert!(!brave::env_fallback_disabled_from(Some("0")));
    assert!(!brave::env_fallback_disabled_from(None));
    assert!(
        brave::missing_credentials_for(true)
            .detail()
            .contains("codetether/brave-search")
    );
    assert!(
        brave::missing_credentials_for(false)
            .detail()
            .contains("BRAVE_API_KEY")
    );
}
