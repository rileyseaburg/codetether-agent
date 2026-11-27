mod overflow_support;
#[path = "overflow_support/view.rs"]
mod support;
use codetether_provider_core::ContentPart;
use overflow_support::{Backend, OVERFLOW};

#[tokio::test]
async fn overflow_compacts_each_retry_preserving_question_and_history() {
    let backend = Backend::new(2, OVERFLOW);
    let mut view = support::View::default();
    let history = overflow_support::history();
    let original = serde_json::to_string(&history).unwrap();
    assert!(
        codetether_side_question::run_ask(
            &mut view,
            &history,
            Some("model"),
            Some(&backend),
            "Why?"
        )
        .await
    );
    let requests = backend.requests.lock().unwrap();
    assert_eq!(requests.len(), 3);
    let sizes: Vec<_> = requests
        .iter()
        .map(|r| serde_json::to_string(&r.messages).unwrap().len())
        .collect();
    assert!(sizes[0] < 27_000 && sizes[1] < sizes[0] && sizes[2] < sizes[1]);
    for request in requests.iter() {
        assert_eq!(request.model, "gpt-6-astra");
        assert!(request.tools.is_empty());
        assert_eq!(request.max_tokens, Some(1024));
        assert_eq!(
            serde_json::to_string(request.messages.last().unwrap()).unwrap(),
            serde_json::to_string(requests[0].messages.last().unwrap()).unwrap()
        );
        assert!(
            request
                .messages
                .iter()
                .flat_map(|m| &m.content)
                .all(|p| matches!(p, ContentPart::Text { .. }))
        );
        let body = serde_json::to_string(&request.messages).unwrap();
        assert!(!body.contains("opaque") && !body.contains("data:image"));
    }
    assert_eq!(serde_json::to_string(&history).unwrap(), original);
    assert_eq!(view.answers, ["/ask → answer"]);
}

#[tokio::test]
async fn permanent_overflow_stops_after_three_calls() {
    let backend = Backend::new(usize::MAX, OVERFLOW);
    let mut view = support::View::default();
    assert!(
        !codetether_side_question::run_ask(
            &mut view,
            &overflow_support::history(),
            None,
            Some(&backend),
            "Why?"
        )
        .await
    );
    assert_eq!(backend.requests.lock().unwrap().len(), 3);
    assert!(view.answers.is_empty());
    assert!(view.status.contains(OVERFLOW));
}

#[tokio::test]
async fn unrelated_errors_are_not_retried() {
    let backend = Backend::new(usize::MAX, "authentication rejected");
    let mut view = support::View::default();
    assert!(!codetether_side_question::run_ask(&mut view, &[], None, Some(&backend), "Why?").await);
    assert_eq!(backend.requests.lock().unwrap().len(), 1);
    assert!(view.answers.is_empty());
    assert!(view.status.contains("authentication rejected"));
}
