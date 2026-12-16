//! Regression for malformed arguments followed by repeated hidden-only turns.
use super::*;
use codetether_context_policy::derivation::completion_limit::for_target;
use codetether_prompt_loop::response::ThinkingOnlyExhausted;
use codetether_provider_core::FinishReason;
#[path = "prompt_thinking_provider.rs"]
mod provider;

#[tokio::test]
async fn malformed_call_then_reasoning_only_stops_without_executing_tools() {
    let provider = Arc::new(provider::HiddenProvider::default());
    let mut registry = ProviderRegistry::new();
    registry.register(provider.clone());
    let (tx, mut rx) = mpsc::channel(64);
    tokio::spawn(async move { while rx.recv().await.is_some() {} });
    let mut session = Session::new().await.unwrap();
    session.metadata.model = Some("zai/glm-5.4".into());
    let result = run_prompt_with_events(
        &mut session,
        "Find the example",
        vec![],
        tx,
        Arc::new(registry),
    )
    .await;
    let error = result.err().expect("must exhaust hidden-only retries");
    let failure = error
        .downcast_ref::<ThinkingOnlyExhausted>()
        .expect("typed error");
    let limits = provider.0.lock().unwrap();
    let expected = [0, 0, 1, 2].map(|n| for_target("zai", "glm-5.4", n));
    assert_eq!(limits.as_slice(), expected);
    assert_eq!(failure.turns, 3);
    assert!(
        !session.messages.iter().any(|message| {
            message.role == Role::Assistant
                && matches!(message.content.as_slice(), [ContentPart::Thinking { .. }])
        }),
        "a provider without replay support should receive only the recovery directive"
    );
    assert_eq!(failure.finish_reason, FinishReason::Length);
    assert_eq!(failure.completion_tokens, expected[3]);
    assert_eq!(failure.max_tokens, limits.last().copied());
    assert_eq!((failure.tools_executed, failure.files_touched), (0, 0));
    assert!(
        session
            .messages
            .iter()
            .any(|message| message.role == Role::Tool)
    );
}
