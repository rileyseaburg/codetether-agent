mod support;
use codetether_goal_core::{TaskLog, TaskState};
use serde_json::json;
use support::call;
#[tokio::test]
async fn completed_claim_cannot_replace_the_saved_task_with_easier_work() {
    let dir = tempfile::tempdir().unwrap();
    let log = TaskLog::at(dir.path().join("tasks.jsonl"));
    call(
        &log,
        json!({"action":"task_add", "id":"photo", "content":"Verify photo-triggered approval"}),
    )
    .await
    .unwrap();
    assert!(
        !call(
            &log,
            json!({"action":"task_add", "id":"photo", "content":"Read code"})
        )
        .await
        .unwrap()
        .success
    );
    assert!(!call(&log, json!({"action":"task_status", "id":"missing", "status":"done", "note":"photo test passed"})).await.unwrap().success);
    assert!(call(&log, json!({"action":"task_status", "id":"photo", "status":"done", "note":"photo test passed"})).await.unwrap().success);
    let state = TaskState::from_log(&log.read_all().await.unwrap());
    assert_eq!(
        state.tasks["photo"].content,
        "Verify photo-triggered approval"
    );
    assert!(
        state.tasks["photo"]
            .last_note
            .as_ref()
            .unwrap()
            .contains("independent review passed")
    );
}
