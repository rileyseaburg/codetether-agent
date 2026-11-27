//! Disabled review commands must preserve the legacy wire and storage boundary.
use codetether_goal_core::Task;
use codetether_task_store_client::{Request, Response};
use codetether_task_store_service::{Reviewer, Store};
use serde_json::json;

struct Never;
impl Reviewer for Never {
    fn verify(&self, _: &Task, _: &str) -> anyhow::Result<String> {
        panic!("disabled review must not run a verifier")
    }
}

#[test]
fn disabled_review_controls_never_create_a_journal() {
    let root = tempfile::tempdir().unwrap();
    let store = Store::new(root.path().into());
    for action in [
        json!({"operation":"review_submit", "protocol":"task-review-v2",
            "request_id":"retry-1", "task_id":"t", "expected_revision":1, "evidence":"claim"}),
        json!({"operation":"review_status", "protocol":"task-review-v2", "review_id":"r"}),
        json!({"operation":"review_cancel", "protocol":"task-review-v2", "review_id":"r"}),
    ] {
        let request: Request = serde_json::from_value(json!({
            "key":"/repo/tasks.jsonl", "action":action
        }))
        .unwrap();
        let error = store.handle(1000, request, &Never).unwrap_err();
        assert!(error.to_string().contains("TASK_REVIEW_UNSUPPORTED"));
        assert!(!root.path().join("1000").exists());
    }
}

#[test]
fn legacy_read_response_has_no_new_fields_or_implicit_capability() {
    let root = tempfile::tempdir().unwrap();
    let request = serde_json::from_value(json!({
        "key":"/repo/tasks.jsonl", "action":{"operation":"read"}
    }))
    .unwrap();
    let reply = Store::new(root.path().into())
        .handle(1000, request, &Never)
        .unwrap();
    let legacy = json!({"events":[], "error":null});
    assert_eq!(serde_json::to_value(reply).unwrap(), legacy);
    assert!(
        serde_json::from_value::<Response>(legacy)
            .unwrap()
            .review
            .is_none()
    );
}

#[test]
fn unknown_review_version_is_not_silently_downgraded() {
    let request = json!({"key":"/repo/tasks.jsonl", "action":{"operation":"capabilities",
        "protocol":"task-review-v3"}});
    assert!(serde_json::from_value::<Request>(request).is_err());
}
