//! Negotiated completion must be pending until the independent owner commits.
mod review_support;
use codetether_goal_core::{SessionTaskStatus, TaskState};
use codetether_session_task::dispatch;
use review_support::{Slow, request, setup};
use std::time::Duration;
#[tokio::test]
async fn negotiated_completion_returns_pending_before_verifier_finishes() {
    let (_dir, log) = setup().await;
    let result = tokio::time::timeout(
        Duration::from_millis(250),
        dispatch::<Slow>(&log, request()),
    )
    .await;
    assert!(
        result.is_ok(),
        "negotiated admission waited for independent review"
    );
    let output = result.unwrap().unwrap();
    assert!(output.success);
    let pending: serde_json::Value = serde_json::from_str(&output.output).unwrap();
    assert_eq!(pending["completion"], "pending");
    let retry = dispatch::<Slow>(&log, request()).await.unwrap();
    let duplicate: serde_json::Value = serde_json::from_str(&retry.output).unwrap();
    assert_eq!(pending["review_id"], duplicate["review_id"]);
    assert_ne!(
        TaskState::from_log(&log.read_all().await.unwrap()).tasks["t"].status,
        SessionTaskStatus::Done
    );
    let cancel = dispatch::<Slow>(&log, serde_json::json!({"action":"review_cancel", "review_id":pending["review_id"], "__ct_task_review_protocol":"task-review-v2"})).await.unwrap();
    let cancelled: serde_json::Value = serde_json::from_str(&cancel.output).unwrap();
    assert_eq!(cancelled["review_state"], "cancelled");
    assert_eq!(cancelled["completion"], "not_complete");
}
#[tokio::test]
async fn query_observes_verified_completion_after_reopen() {
    let (_dir, log) = setup().await;
    let submitted = dispatch::<Slow>(&log, request()).await.unwrap();
    let record: serde_json::Value = serde_json::from_str(&submitted.output).unwrap();
    let query = serde_json::json!({"action":"review_status", "review_id":record["review_id"], "__ct_task_review_protocol":"task-review-v2"});
    tokio::time::timeout(Duration::from_secs(5), async {
        loop {
            let result = dispatch::<Slow>(&log, query.clone()).await.unwrap();
            let current: serde_json::Value = serde_json::from_str(&result.output).unwrap();
            if current["completion"] == "complete" {
                break;
            }
            tokio::time::sleep(Duration::from_millis(20)).await;
        }
    })
    .await
    .unwrap();
    let reopened = codetether_goal_core::TaskLog::local(log.path());
    assert_eq!(
        TaskState::from_log(&reopened.read_all().await.unwrap()).tasks["t"].status,
        SessionTaskStatus::Done
    );
}
