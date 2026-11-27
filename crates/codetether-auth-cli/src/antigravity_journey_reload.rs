//! Reconstruct a fresh provider from persisted fields and make an authenticated call.
use codetether_provider_core::{CompletionRequest, ContentPart, Message, Provider, Role};
use codetether_provider_gemini_cli::{GeminiCliCredentials, GeminiCliProvider};
use codetether_secrets::ProviderSecrets;

pub(super) async fn complete(record: ProviderSecrets, endpoint: &str) {
    let creds =
        GeminiCliCredentials::from_provider_fields(&record.extra, record.api_key.as_deref());
    let provider = GeminiCliProvider::with_options(
        creds,
        None,
        endpoint.into(),
        "v1internal".into(),
        format!("{endpoint}/token"),
    )
    .unwrap();
    let response = provider
        .complete(CompletionRequest {
            messages: vec![Message {
                role: Role::User,
                content: vec![ContentPart::Text {
                    text: "ping".into(),
                }],
            }],
            tools: vec![],
            model: "gemini-2.5-pro".into(),
            temperature: None,
            top_p: None,
            max_tokens: None,
            stop: vec![],
        })
        .await
        .unwrap();
    assert!(matches!(response.message.content.first(),
        Some(ContentPart::Text { text }) if text == "journey ok"));
}
