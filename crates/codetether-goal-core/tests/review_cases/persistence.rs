use super::support::*;
use codetether_goal_core::{SessionTaskStatus, TaskEvent, TaskLog, TaskState, review::*};

#[tokio::test]
async fn versioned_journal_replays_and_rejects_unknown_schema() {
    let dir = tempfile::tempdir().unwrap();
    let log = TaskLog::at(dir.path().join("tasks.jsonl"));
    log.append(&TaskEvent::TaskAdded {
        at: chrono::Utc::now(),
        id: "task".into(),
        content: "Verify behavior".into(),
        parent_id: None,
    })
    .await
    .unwrap();
    let (queued_state, queued) = queued();
    log.append(&TaskEvent::TaskReview(ReviewEvent::new(queued)))
        .await
        .unwrap();
    assert_eq!(
        TaskState::from_log(&log.read_all().await.unwrap()).reviews,
        queued_state.reviews
    );
    let (running_state, running) = running();
    let passed = passed(&running_state, &running);
    for record in [running, passed] {
        log.append(&TaskEvent::TaskReview(ReviewEvent::new(record)))
            .await
            .unwrap();
    }
    let replayed = TaskState::from_log(&log.read_all_blocking().unwrap());
    assert_eq!(replayed.tasks["task"].status, SessionTaskStatus::Done);
    let mut event = serde_json::to_value(TaskEvent::TaskReview(ReviewEvent::new(
        replayed.reviews.values().next().unwrap().clone(),
    )))
    .unwrap();
    event["schema_version"] = serde_json::json!(999);
    std::fs::write(log.path(), format!("{event}\n")).unwrap();
    assert!(log.read_all().await.is_err());
    assert!(log.read_all_blocking().is_err());
}

#[test]
fn legacy_snapshots_default_new_maps() {
    let state: TaskState = serde_json::from_value(serde_json::json!({
        "goal":null, "answer_review":null, "tasks":{}
    }))
    .unwrap();
    assert!(state.reviews.is_empty());
    assert!(state.task_revisions.is_empty());
}
