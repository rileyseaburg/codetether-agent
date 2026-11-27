use crate::support::{calls, execution::Execution, session::Session};
use std::sync::atomic::Ordering;
#[tokio::test]
async fn successful_batch_checkpoints_every_result() {
    let mut session = Session::default();
    let execution = Execution::default();
    let (tx, _rx) = tokio::sync::mpsc::channel(64);
    let mut calls = calls();
    calls[0].2 = serde_json::json!({});
    assert!(
        codetether_tool_parallel::try_execute::<()>(&mut session, &calls, &execution, &tx, &mut 0)
            .await
            .unwrap()
    );
    assert_eq!(session.persisted.lock().unwrap().len(), 2);
    assert_eq!(session.saves.load(Ordering::SeqCst), 3);
    assert_eq!(execution.calls.load(Ordering::SeqCst), 2);
}
