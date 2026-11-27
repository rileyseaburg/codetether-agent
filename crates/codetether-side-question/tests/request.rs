mod support;
use codetether_provider_core::{ContentPart, Message, Role};
use std::sync::{Arc, atomic::Ordering};

#[tokio::test]
async fn large_history_can_display_an_answer_without_sending_the_full_transcript() {
    let backend = Arc::new(support::Backend::default());
    let mut view = support::View::default();
    let history = vec![
        Message {
            role: Role::Assistant,
            content: vec![ContentPart::Text {
                text: "old output ".repeat(100)
            }]
        };
        6000
    ];
    assert!(
        codetether_side_question::run_ask(
            &mut view,
            &history,
            Some("model"),
            Some(&backend),
            "Explain the Terraform change exactly."
        )
        .await
    );
    assert_eq!(backend.0.load(Ordering::SeqCst), 1);
    assert_eq!(view.answers, ["/ask → The explanation is ready."]);
    assert_eq!(history.len(), 6000);
}

#[tokio::test]
async fn oversized_question_does_not_call_provider_or_claim_to_have_answered() {
    let backend = Arc::new(support::Backend::default());
    let mut view = support::View::default();
    assert!(
        !codetether_side_question::run_ask(
            &mut view,
            &[],
            None,
            Some(&backend),
            &"x".repeat(30_000)
        )
        .await
    );
    assert_eq!(backend.0.load(Ordering::SeqCst), 0);
    assert!(view.answers.is_empty());
    assert!(view.status.contains("question itself exceeds"));
}
