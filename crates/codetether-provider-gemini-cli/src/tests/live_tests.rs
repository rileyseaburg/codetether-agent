//! Live smoke test against Antigravity using local cached OAuth credentials.
use crate::GeminiCliProvider;
use codetether_provider_core::{
    CompletionRequest, ContentPart, Message, Provider, Role, StreamChunk,
};
use futures::StreamExt;

#[tokio::test]
#[ignore = "requires live Antigravity OAuth cache at ~/.gemini/jetski-standalone-oauth-token"]
async fn live_list_models_and_stream_completion() {
    let provider = GeminiCliProvider::from_env_or_cache().expect("load cached creds");
    let models = provider.list_models().await.expect("list_models");
    assert!(
        models.iter().any(|m| m.id == "gemini-3.8-flash-medium"),
        "expected gemini-3.8-flash-medium in {} discovered models",
        models.len()
    );
    let mut stream = provider
        .complete_stream(CompletionRequest {
            messages: vec![Message {
                role: Role::User,
                content: vec![ContentPart::Text {
                    text: "Reply with exactly: antigravity ok".into(),
                }],
            }],
            tools: vec![],
            model: "gemini-3.8-flash-medium".into(),
            temperature: None,
            top_p: None,
            max_tokens: None,
            stop: vec![],
        })
        .await
        .expect("complete_stream");
    let mut text = String::new();
    while let Some(chunk) = stream.next().await {
        match chunk {
            StreamChunk::Text(t) => text.push_str(&t),
            StreamChunk::Error(e) => panic!("stream error: {e}"),
            _ => {}
        }
    }
    println!("LIVE_MODELS={} LIVE_TEXT={:?}", models.len(), text);
    assert!(
        text.to_lowercase().contains("antigravity ok"),
        "got: {text}"
    );
}
