//! Reader-first negotiation is explicit; clients cannot set service authority.
use codetether_goal_core::Task;
use codetether_task_store_client::Request;
use codetether_task_store_service::{Reviewer, Store};
struct Never;
impl Reviewer for Never {
    fn verify(&self, _: &Task, _: &str) -> anyhow::Result<String> {
        panic!("capability negotiation must not invoke the verifier")
    }
}
#[test]
fn disabled_service_advertises_no_async_capability() {
    let root = tempfile::tempdir().unwrap();
    let request: Request = serde_json::from_value(serde_json::json!({
        "key":"/repo/session.tasks.jsonl",
        "action":{"operation":"capabilities", "protocol":"task-review-v2"}
    }))
    .expect("new readers recognize capability negotiation");
    let reply = Store::new(root.path().into())
        .handle(1000, request, &Never)
        .unwrap();
    let value = serde_json::to_value(reply).unwrap();
    assert_eq!(value["review"]["supported"], false);
    assert!(!root.path().join("1000").exists());
}
#[test]
fn submission_rejects_client_selected_authority() {
    let mut action = serde_json::json!({"operation":"review_submit", "protocol":"task-review-v2",
        "request_id":"retry-1", "task_id":"t", "expected_revision":1, "evidence":"observed tests"});
    assert!(
        serde_json::from_value::<Request>(serde_json::json!({
            "key":"/repo/session.tasks.jsonl", "action":action.clone()
        }))
        .is_ok(),
        "rejecting unknown operations is not authority-field validation"
    );
    for field in [
        "workspace",
        "reviewer",
        "policy",
        "session_id",
        "receipt",
        "deadline_ms",
    ] {
        action[field] = "forged".into();
        assert!(
            serde_json::from_value::<Request>(serde_json::json!({
                "key":"/repo/session.tasks.jsonl", "action":action
            }))
            .is_err(),
            "client selected {field}"
        );
        action.as_object_mut().unwrap().remove(field);
    }
}
