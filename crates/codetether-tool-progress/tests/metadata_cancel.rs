use codetether_tool_progress::{MetadataSink, current_metadata, with_metadata};
use std::{
    future::pending,
    sync::{Arc, Mutex},
};

#[tokio::test]
async fn cancelling_scope_closes_captured_route() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let output = Arc::clone(&seen);
    let captured = Arc::new(Mutex::new(None));
    let holder = Arc::clone(&captured);
    let task = tokio::spawn(with_metadata(
        Some(MetadataSink::new(move |value| {
            output.lock().unwrap().push(value);
        })),
        async move {
            *holder.lock().unwrap() = current_metadata();
            pending::<()>().await;
        },
    ));
    while captured.lock().unwrap().is_none() {
        tokio::task::yield_now().await;
    }
    task.abort();
    assert!(task.await.unwrap_err().is_cancelled());
    captured
        .lock()
        .unwrap()
        .as_ref()
        .unwrap()
        .send(serde_json::json!("late"));
    assert!(seen.lock().unwrap().is_empty());
}
