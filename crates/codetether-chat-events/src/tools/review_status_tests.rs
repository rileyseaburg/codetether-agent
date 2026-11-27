//! Presentation regressions; no test has been executed for this change.
use super::review_status::status;
use serde_json::{Value, json};
fn metadata(stage: &str) -> Value {
    json!({"verifier_progress": {"version": 1, "progress": {
        "stage": stage, "elapsed_ms": 12000,
        "counts": {"tools_started": 3, "tools_finished": 2},
        "output": "DO_NOT_DISPLAY", "reasoning": "DO_NOT_DISPLAY",
    }}})
}
#[test]
fn finite_status_does_not_echo_arbitrary_metadata() {
    let text = status(&metadata("review_started")).unwrap();
    assert!(text.contains("12s"));
    assert!(text.contains("2 returned"));
    assert!(!text.contains("DO_NOT_DISPLAY"));
    assert!(status(&metadata("DO_NOT_DISPLAY")).is_none());
}
#[test]
fn reviewer_pass_is_not_presented_as_task_completion() {
    let text = status(&metadata("passed")).unwrap();
    assert!(text.contains("awaiting task state"));
    assert!(!text.contains("task done"));
}
#[test]
fn unknown_versions_and_missing_counters_are_ignored() {
    let mut value = metadata("review_started");
    value["verifier_progress"]["version"] = json!(2);
    assert!(status(&value).is_none());
    value["verifier_progress"]["version"] = json!(1);
    value["verifier_progress"]["progress"]["counts"] = Value::Null;
    assert!(status(&value).is_none());
}
