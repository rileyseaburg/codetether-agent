//! Coordinator events follow durable state and survive slow subscribers.
mod common;
use codetether_review_coordinator::Coordinator;
use codetether_review_progress::ReviewStage as S;
use std::{sync::Arc, time::Duration};

#[tokio::test]
async fn stages_and_heartbeat_precede_durable_terminal_handoff() {
    let dir = tempfile::tempdir().unwrap();
    let (log, request) = common::setup(dir.path()).await;
    let runner = Arc::new(common::TestRunner::default());
    let owner = Coordinator::new(runner.clone(), Default::default());
    let mut events = owner.subscribe();
    let record = owner.submit(&log, request).await.unwrap();
    tokio::time::timeout(Duration::from_secs(2), runner.entered.notified())
        .await
        .unwrap();
    let mut previous = 0;
    let mut stages = Vec::new();
    let heartbeat = tokio::time::timeout(Duration::from_secs(6), async {
        loop {
            let event = events.recv().await.unwrap();
            assert_eq!(event.review_id.as_str(), record.id);
            assert!(event.sequence > previous);
            previous = event.sequence;
            stages.push(event.stage);
            if event.heartbeat {
                break event;
            }
        }
    })
    .await
    .unwrap();
    assert_eq!(heartbeat.stage, S::ReviewStarted);
    assert_eq!(
        &stages[..4],
        &[S::Admitted, S::Queued, S::Snapshot, S::ReviewStarted]
    );
    runner.release.notify_one();
    tokio::time::timeout(Duration::from_secs(2), async {
        loop {
            let event = events.recv().await.unwrap();
            assert!(event.sequence > previous);
            previous = event.sequence;
            if event.stage == S::Passed {
                break;
            }
        }
    })
    .await
    .unwrap();
    assert_eq!(
        owner.status(&log, &record.id).await.unwrap().status,
        codetether_goal_core::review::ReviewStatus::Passed
    );
}
