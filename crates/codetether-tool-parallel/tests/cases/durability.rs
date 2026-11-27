use crate::support::{calls, execution::Execution, session::Session};
use codetether_provider_core::ContentPart;
use codetether_tool_parallel::try_execute;
use std::{sync::atomic::Ordering, time::Duration};

#[tokio::test]
async fn completed_sibling_is_durable_while_another_hangs() {
    let mut session = Session::default();
    let execution = Execution::default();
    let (tx, _rx) = tokio::sync::mpsc::channel(64);
    let mut misses = 0;
    assert!(
        tokio::time::timeout(
            Duration::from_millis(100),
            try_execute::<()>(&mut session, &calls(), &execution, &tx, &mut misses)
        )
        .await
        .is_err()
    );
    let saved = session.persisted.lock().unwrap();
    assert_eq!(saved.len(), 1);
    assert!(
        matches!(&saved[0].content[0], ContentPart::ToolResult { tool_call_id, .. } if tool_call_id == "fast")
    );
    assert_eq!(session.saves.load(Ordering::SeqCst), 2);
}
