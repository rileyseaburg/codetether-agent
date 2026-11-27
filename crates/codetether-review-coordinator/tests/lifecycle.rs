//! Connected durable admission, finalization and cancellation behavior.
mod common;
use codetether_goal_core::{SessionTaskStatus, TaskState, review::ReviewStatus};
use codetether_review_coordinator::Coordinator;
use std::{
    sync::{Arc, atomic::Ordering},
    time::Duration,
};

#[tokio::test]
async fn admission_is_pending_idempotent_and_later_commits_once() {
    let dir = tempfile::tempdir().unwrap();
    let (log, request) = common::setup(dir.path()).await;
    let runner = Arc::new(common::TestRunner::default());
    let owner = Coordinator::new(runner.clone(), Default::default());
    let record = owner.submit(&log, request.clone()).await.unwrap();
    assert_eq!(record.status, ReviewStatus::Queued);
    runner.entered.notified().await;
    let duplicate = owner.submit(&log, request).await.unwrap();
    assert_eq!(record.id, duplicate.id);
    assert_eq!(
        TaskState::from_log(&log.read_all().await.unwrap()).tasks["t"].status,
        SessionTaskStatus::Pending
    );
    runner.release.notify_one();
    tokio::time::timeout(Duration::from_secs(3), async {
        while owner.status(&log, &record.id).await.unwrap().status != ReviewStatus::Passed {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();
    assert_eq!(
        TaskState::from_log(&log.read_all().await.unwrap()).tasks["t"].status,
        SessionTaskStatus::Done
    );
}

#[tokio::test]
async fn cancelling_a_review_fences_and_stops_its_inflight_future() {
    let dir = tempfile::tempdir().unwrap();
    let (log, request) = common::setup(dir.path()).await;
    let runner = Arc::new(common::TestRunner::default());
    let owner = Coordinator::new(runner.clone(), Default::default());
    let record = owner.submit(&log, request).await.unwrap();
    runner.entered.notified().await;
    owner.cancel(&log, &record.id).await.unwrap();
    tokio::time::sleep(Duration::from_millis(50)).await;
    assert!(
        !runner.active.load(Ordering::SeqCst),
        "cancelled verifier kept executing"
    );
    assert_eq!(
        owner.status(&log, &record.id).await.unwrap().status,
        ReviewStatus::Cancelled
    );
}
