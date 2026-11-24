//! Identity validation rejects cross-run and stale cancellation requests.
use super::Request;
pub(super) fn row() -> serde_json::Value {
    serde_json::json!({"task_id":"task","run_id":"run","resume_attempt":2,
        "cancellation_request":{"id":"cancel","resume_attempt":2}})
}
#[test]
fn binds_cancellation_to_owned_execution() {
    let request = Request::from_run(&row(), "task", "run", 2)
        .unwrap()
        .unwrap();
    assert_eq!(
        (
            request.id(),
            request.task(),
            request.run(),
            request.resume_attempt()
        ),
        ("cancel", "task", "run", 2)
    );
    assert_eq!(
        request.payload(),
        serde_json::json!({"task_id":"task","run_id":"run","cancellation_id":"cancel"})
    );
    assert!(Request::from_run(&row(), "other", "run", 2).is_err());
    assert!(Request::from_run(&row(), "task", "other", 2).is_err());
    assert!(Request::from_run(&row(), "task", "run", 3).is_err());
}
