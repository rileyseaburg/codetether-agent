mod overflow_support;
#[path = "overflow_support/view.rs"]
mod view;
use overflow_support::{Backend, OVERFLOW};

#[tokio::test]
async fn question_too_large_for_retry_is_not_truncated_or_sent_again() {
    let backend = Backend::new(usize::MAX, OVERFLOW);
    let mut view = view::View::default();
    let question = "q".repeat(9000);
    assert!(
        !codetether_side_question::run_ask(
            &mut view,
            &overflow_support::history(),
            None,
            Some(&backend),
            &question
        )
        .await
    );
    let requests = backend.requests.lock().unwrap();
    assert_eq!(requests.len(), 1);
    let codetether_provider_core::ContentPart::Text { text } =
        &requests[0].messages.last().unwrap().content[0]
    else {
        panic!("question missing")
    };
    assert!(text.ends_with(&question));
    assert!(view.answers.is_empty());
    assert!(view.status.contains("question itself exceeds"));
    assert!(view.status.contains(OVERFLOW));
}

#[tokio::test]
async fn irreducible_context_is_never_replayed_unchanged() {
    let backend = Backend::new(usize::MAX, OVERFLOW);
    let mut view = view::View::default();
    assert!(!codetether_side_question::run_ask(&mut view, &[], None, Some(&backend), "Why?").await);
    assert_eq!(backend.requests.lock().unwrap().len(), 1);
    assert!(view.answers.is_empty());
    assert!(view.status.contains("cannot be reduced further"));
    assert!(view.status.contains(OVERFLOW));
}
