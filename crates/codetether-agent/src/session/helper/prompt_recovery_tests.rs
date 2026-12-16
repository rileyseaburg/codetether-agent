//! End-to-end checks through the native prompt runner.
use super::*;
use codetether_provider_core::{
    CompletionRequest, FinishReason as Reason,
    StreamChunk::{self, *},
};
#[path = "prompt_deadline_tests.rs"]
mod deadline;
#[path = "prompt_greeting_tests.rs"]
mod greeting;
#[path = "prompt_scripted_provider.rs"]
mod provider;
#[path = "prompt_qwen4_tests.rs"]
mod qwen4;
#[path = "prompt_stall_tests.rs"]
mod stall;

async fn run(next: fn(usize, CompletionRequest) -> Vec<StreamChunk>) -> anyhow::Result<String> {
    let mut registry = ProviderRegistry::new();
    registry.register(Arc::new(provider::Script("mock", Default::default(), next)));
    let (tx, mut rx) = mpsc::channel(64);
    tokio::spawn(async move { while rx.recv().await.is_some() {} });
    let mut session = Session::new().await?;
    session.metadata.model = Some("mock/test".into());
    let result =
        run_prompt_with_events(&mut session, "hello", vec![], tx, Arc::new(registry)).await;
    assert_eq!(
        session
            .messages
            .iter()
            .filter(|m| m.role == Role::User)
            .count(),
        1
    );
    Ok(result?.text)
}

#[tokio::test]
async fn replay_reasoning_then_replace_clipped_answer() {
    let text = run(|i, request| match i {
        0 => vec![Thinking("hidden".into())],
        1 => {
            assert!(request.messages.iter().any(|m| m.role == Role::Assistant &&
                matches!(&m.content[..], [ContentPart::Thinking { text, .. }] if text == "hidden")));
            vec![Text("partial".into()), StreamChunk::FinishReason(Reason::Length)]
        }
        2 => vec![Text("complete".into())],
        _ => panic!("unexpected retry"),
    }).await.unwrap();
    assert_eq!(text, "complete");
}
