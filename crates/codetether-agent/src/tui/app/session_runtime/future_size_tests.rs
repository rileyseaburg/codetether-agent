use std::{future::Future, sync::Arc};

use crate::{provider::ProviderRegistry, session::Session};

// Infer the future type without constructing a potentially large temporary.
// This reports a size regression instead of aborting the test suite.
fn future_size<F: Future>(_: impl FnOnce() -> F) -> usize {
    std::mem::size_of::<F>()
}

#[tokio::test]
async fn prompt_execution_future_stays_small() {
    let session = Session::new().await.expect("session");
    let request = super::PromptRequest::new(
        session,
        "hello".into(),
        Vec::new(),
        Arc::new(ProviderRegistry::new()),
        None,
        None,
    );
    let (events, _) = tokio::sync::mpsc::channel(4);
    let (notices, _) = tokio::sync::mpsc::channel(4);
    let size = future_size(|| {
        super::execute::run(
            request,
            events,
            notices,
            Arc::new(tokio::sync::Notify::new()),
            codetether_session_control::ActiveCancel::default(),
        )
    });
    assert!(size < 64 * 1024, "executor future occupies {size} bytes");
}
