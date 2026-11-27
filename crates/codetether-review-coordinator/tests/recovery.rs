//! Restart fixtures exercise durable admission, not a second model invocation.
mod common;
use codetether_goal_core::{
    TaskEvent, TaskState,
    review::{self, ReviewEvent, ReviewStatus as S},
};
use codetether_review_coordinator::Coordinator;
use std::{sync::Arc, time::Duration};

#[tokio::test]
async fn restart_resumes_only_unclaimed_work_and_preserves_identity() {
    let dir = tempfile::tempdir().unwrap();
    let (log, request) = common::setup(dir.path()).await;
    let state = TaskState::from_log(&log.read_all().await.unwrap());
    let queued = review::admit(&state, &request, chrono::Utc::now().timestamp_millis()).unwrap();
    log.append(&TaskEvent::TaskReview(ReviewEvent::new(queued.clone())))
        .await
        .unwrap();
    let runner = Arc::new(common::TestRunner::default());
    let owner = Coordinator::new(runner.clone(), Default::default());
    owner.recover(&log).await.unwrap();
    tokio::time::timeout(Duration::from_secs(2), runner.entered.notified())
        .await
        .unwrap();
    owner.recover(&log).await.unwrap();
    assert_eq!(owner.status(&log, &queued.id).await.unwrap().attempt, 1);
    runner.release.notify_one();
    tokio::time::timeout(Duration::from_secs(2), async {
        while owner.status(&log, &queued.id).await.unwrap().status != S::Passed {
            tokio::time::sleep(Duration::from_millis(5)).await;
        }
    })
    .await
    .unwrap();
    assert_eq!(owner.submit(&log, request).await.unwrap().id, queued.id);
}

#[tokio::test]
async fn restart_does_not_repeat_a_possibly_accepted_provider_call() {
    let dir = tempfile::tempdir().unwrap();
    let (log, request) = common::setup(dir.path()).await;
    let state = TaskState::from_log(&log.read_all().await.unwrap());
    let queued = review::admit(&state, &request, chrono::Utc::now().timestamp_millis()).unwrap();
    log.append(&TaskEvent::TaskReview(ReviewEvent::new(queued.clone())))
        .await
        .unwrap();
    let state = TaskState::from_log(&log.read_all().await.unwrap());
    let running = review::transition(
        &state,
        &queued.id,
        1,
        S::Running,
        None,
        None,
        None,
        chrono::Utc::now().timestamp_millis(),
    )
    .unwrap();
    log.append(&TaskEvent::TaskReview(ReviewEvent::new(running)))
        .await
        .unwrap();
    let runner = Arc::new(common::TestRunner::default());
    let owner = Coordinator::new(runner.clone(), Default::default());
    owner.recover(&log).await.unwrap();
    let recovered = owner.status(&log, &queued.id).await.unwrap();
    assert_eq!(recovered.status, S::Unavailable);
    assert!(recovered.report.unwrap().contains("outcome_unknown"));
    assert_eq!(recovered.attempt, 1);
    assert!(!runner.active.load(std::sync::atomic::Ordering::SeqCst));
}
