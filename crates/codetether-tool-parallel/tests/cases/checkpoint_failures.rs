use crate::support::{calls, execution::Execution, session::Session};
use codetether_tool_parallel::try_execute;
use std::sync::atomic::Ordering;

#[tokio::test]
async fn completion_checkpoint_failure_is_an_error_not_fallback() {
    let mut session = Session {
        fail_at: Some(2),
        ..Session::default()
    };
    let execution = Execution::default();
    let (tx, _rx) = tokio::sync::mpsc::channel(64);
    let error = try_execute::<()>(&mut session, &calls(), &execution, &tx, &mut 0)
        .await
        .unwrap_err();
    assert!(error.to_string().contains("checkpoint failed"));
    assert_eq!(session.messages.len(), 1);
}

#[tokio::test]
async fn initial_checkpoint_failure_prevents_execution() {
    let mut session = Session {
        fail_at: Some(1),
        ..Session::default()
    };
    let execution = Execution::default();
    let (tx, _rx) = tokio::sync::mpsc::channel(64);
    assert!(
        try_execute::<()>(&mut session, &calls(), &execution, &tx, &mut 0)
            .await
            .is_err()
    );
    assert_eq!(execution.calls.load(Ordering::SeqCst), 0);
}
