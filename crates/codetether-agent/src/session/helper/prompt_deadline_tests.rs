//! Exercise the provider deadline with simulated time.
use super::*;
#[tokio::test(start_paused = true)]
async fn endless_heartbeats_cannot_defeat_step_timeout() {
    let provider: Arc<dyn crate::provider::Provider> =
        Arc::new(provider::Script("mock", Default::default(), |_, _| vec![]));
    let request = CompletionRequest {
        model: "test".into(),
        messages: vec![],
        tools: vec![],
        max_tokens: None,
        temperature: None,
        top_p: None,
        stop: vec![],
    };
    let step =
        codetether_provider_step::complete_step::<()>(&provider, request, "test", true, None);
    let guard = std::time::Duration::from_secs(3600);
    let error = tokio::time::timeout(guard, step)
        .await
        .unwrap()
        .unwrap_err();
    assert!(error.to_string().contains("step timeout"), "{error:?}");
}

#[tokio::test]
async fn terminal_provider_failure_does_not_trigger_reasoning_retry() {
    let error = run(|i, _| {
        assert_eq!(i, 0);
        vec![
            Thinking("hidden".into()),
            StreamChunk::FinishReason(Reason::Error),
        ]
    })
    .await
    .unwrap_err();
    assert!(error.to_string().contains("Provider stopped"));
}
