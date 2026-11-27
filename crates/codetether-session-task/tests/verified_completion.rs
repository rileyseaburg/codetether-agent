mod support;
use codetether_goal_core::{SessionTaskStatus, TaskLog, TaskState};
use serde_json::json;
use support::call;
#[tokio::test]
async fn completion_requires_evidence_and_independent_review() {
    let dir = tempfile::tempdir().unwrap();
    let log = TaskLog::at(dir.path().join("tasks.jsonl"));
    call(
        &log,
        json!({"action":"task_add", "id":"photo", "content":"Verify photo-triggered approval"}),
    )
    .await
    .unwrap();
    for note in ["", "code looks correct", "stop test without photo"] {
        assert!(
            !call(
                &log,
                json!({"action":"task_status", "id":"photo", "status":"done", "note":note})
            )
            .await
            .unwrap()
            .success
        );
    }
    assert!(
        call(
            &log,
            json!({"action":"task_status", "id":"photo", "status":"done", "note":"offline"})
        )
        .await
        .is_err()
    );
    let state = TaskState::from_log(&log.read_all().await.unwrap());
    assert_eq!(state.tasks["photo"].status, SessionTaskStatus::Pending);
    assert!(call(&log, json!({"action":"task_status", "id":"photo", "status":"done", "note":"photo test passed"})).await.unwrap().success);
    let state = TaskState::from_log(&log.read_all().await.unwrap());
    assert_eq!(state.tasks["photo"].status, SessionTaskStatus::Done);
    assert!(state.goal.is_none());
}
