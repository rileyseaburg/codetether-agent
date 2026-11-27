//! Durable control/query operations are independent of process-local ownership.
mod common;
use codetether_review_coordinator::Coordinator;
use std::{
    sync::{Arc, atomic::Ordering},
    time::Duration,
};
#[tokio::test]
async fn another_owner_can_retry_and_cancel_without_executing_duplicate_work() {
    let dir = tempfile::tempdir().unwrap();
    let (log, request) = common::setup(dir.path()).await;
    let runner = Arc::new(common::TestRunner::default());
    let first = Coordinator::new(runner.clone(), Default::default());
    let second = Coordinator::new(runner.clone(), Default::default());
    let record = first.submit(&log, request.clone()).await.unwrap();
    runner.entered.notified().await;
    let duplicate = second.submit(&log, request.clone()).await.unwrap();
    assert_eq!(record.id, duplicate.id);
    let mut conflicting = request;
    conflicting.evidence = "different".into();
    assert!(
        second
            .submit(&log, conflicting)
            .await
            .unwrap_err()
            .to_string()
            .contains("IDEMPOTENCY_CONFLICT")
    );
    second.cancel(&log, &record.id).await.unwrap();
    tokio::time::timeout(Duration::from_secs(2), async {
        while runner.active.load(Ordering::SeqCst) {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("worker ignored durable cancellation through another owner");
}
