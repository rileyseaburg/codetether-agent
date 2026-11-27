mod terminal_support;
use codetether_prompt_loop::{StepFlow, terminal::finish_or_retry};
use codetether_provider_core::{
    CompletionResponse, ContentPart, FinishReason, Message, Role, Usage,
};
use terminal_support::State;
fn status() -> CompletionResponse {
    CompletionResponse {
        message: Message {
            role: Role::Assistant,
            content: vec![ContentPart::Text {
                text: "The checks are still running.".into(),
            }],
        },
        usage: Usage::default(),
        finish_reason: FinishReason::Stop,
    }
}
#[tokio::test]
async fn status_reply_continues_pending_checks_before_validation_or_finalization() {
    let mut host = State::new();
    host.progress.output = "The checks are still running.".into();
    assert!(matches!(
        finish_or_retry(&mut host, status()).await.unwrap(),
        StepFlow::Continue
    ));
    assert!(!host.finalized);
    assert!(!host.validated);
    assert_eq!(host.messages.len(), 2);
    assert!(host.progress.output.is_empty());
    host.pending = false;
    assert!(matches!(
        finish_or_retry(&mut host, status()).await.unwrap(),
        StepFlow::Finish
    ));
    assert!(host.validated);
    assert!(host.finalized);
}
