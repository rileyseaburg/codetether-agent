//! Regression tests for durable review admission and atomic completion.
#[path = "review_cases/deadline.rs"]
mod deadline;
#[path = "review_cases/finalizing.rs"]
mod finalizing;
#[path = "review_cases/forgery.rs"]
mod forgery;
#[path = "review_cases/stale.rs"]
mod stale;
use codetether_goal_core::TaskEvent;
use serde_json::json;
#[path = "review_cases/admission.rs"]
mod admission;
#[path = "review_cases/completion.rs"]
mod completion;
#[path = "review_cases/guards.rs"]
mod guards;
#[path = "review_cases/persistence.rs"]
mod persistence;
#[path = "review_cases/prerequisites.rs"]
mod prerequisites;
#[path = "review_cases/recovery.rs"]
mod recovery;
#[path = "review_support/mod.rs"]
mod support;

#[test]
fn task_review_v2_is_a_decodable_journal_event() {
    let value = json!({
        "kind": "task_review", "schema_version": 2,
        "record": {
            "id": "review-id", "descriptor_digest": "digest", "status": "queued",
            "lease_generation": 0, "attempt": 0, "requested_at_ms": 10,
            "input_digest": null, "report": null, "verifier": null,
            "request": {"request_id":"request", "task_id":"task", "expected_revision":1,
                "evidence":"tests", "workspace":"/repo", "policy":"v2",
                "deadline_ms":1000, "session_id":"session"}
        }
    });
    let event: TaskEvent = serde_json::from_value(value).expect("v2 event must decode");
    assert_eq!(serde_json::to_value(event).unwrap()["kind"], "task_review");
}
