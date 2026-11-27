use crate::support::execution::Execution;
use std::{sync::atomic::Ordering, time::Instant};

async fn invoke(execution: &Execution) -> bool {
    codetether_tool_execution::execute::<()>(
        execution,
        "read",
        &serde_json::json!({}),
        "test-session",
        Instant::now(),
        None,
    )
    .await
    .1
}

#[tokio::test]
async fn hold_between_calls_blocks_the_next_execution() {
    let execution = Execution::default();
    assert!(invoke(&execution).await);
    execution.held.store(true, Ordering::SeqCst);
    assert!(!invoke(&execution).await);
    assert_eq!(execution.calls.load(Ordering::SeqCst), 1);
}

#[tokio::test]
async fn hold_during_policy_wait_prevents_execution() {
    let execution = Execution {
        hold_during_policy: true,
        ..Execution::default()
    };
    assert!(!invoke(&execution).await);
    assert_eq!(execution.calls.load(Ordering::SeqCst), 0);
}
