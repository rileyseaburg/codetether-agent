//! Historical reviews do not imply the current task is still complete.
mod review_support;
use codetether_session_task::dispatch;
use review_support::{Slow, request, setup};
#[tokio::test]
async fn old_pass_remains_historical_after_task_reopened() {
    let (_dir, log) = setup().await;
    let first = dispatch::<Slow>(&log, request()).await.unwrap();
    let admitted: serde_json::Value = serde_json::from_str(&first.output).unwrap();
    let query = serde_json::json!({"action":"review_status", "review_id":admitted["review_id"], "__ct_task_review_protocol":"task-review-v2"});
    tokio::time::timeout(std::time::Duration::from_secs(5), async {
        loop {
            let output = dispatch::<Slow>(&log, query.clone()).await.unwrap().output;
            if serde_json::from_str::<serde_json::Value>(&output).unwrap()["completion"]
                == "complete"
            {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
    })
    .await
    .unwrap();
    dispatch::<Slow>(
        &log,
        serde_json::json!({"action":"task_status", "id":"t", "status":"in_progress"}),
    )
    .await
    .unwrap();
    for call in [query, request()] {
        let output = dispatch::<Slow>(&log, call).await.unwrap().output;
        let current: serde_json::Value = serde_json::from_str(&output).unwrap();
        assert_eq!(
            current["review_state"], "passed",
            "historical verdict must be preserved"
        );
        assert_eq!(
            current["completion"], "not_complete",
            "old PASS reported current completion"
        );
        assert_eq!(current["task_status"], "in_progress");
        assert_eq!(current["task_revision"], 3);
        assert_eq!(current["reviewed_task_revision"], 1);
    }
}
