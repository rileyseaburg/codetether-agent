//! Responses for pre-start cancellation admission tests.
use serde_json::{Value, json};
pub(super) fn claim() -> Value {
    json!({"task_id":"task","worker_id":"worker","run_id":"run","resume_attempt":2})
}
pub(super) fn page() -> String {
    let run = json!({"task_id":"task","run_id":"run","resume_attempt":2,"cancellation_request":{"id":"cancel","resume_attempt":2}});
    json!({"runs":[run],"next_cursor":null}).to_string()
}
type Responses = Vec<(u16, String)>;
pub(super) fn cases() -> Vec<(Responses, i32)> {
    let receipt = json!({"task_id":"task","run_id":"run","status":"cancelled"}).to_string();
    let absent = json!({"runs":[],"next_cursor":null}).to_string();
    vec![
        (vec![(200, page()), (200, receipt)], 0),
        (vec![(200, absent)], 1),
        (vec![(503, "unavailable".into())], -1),
        (vec![(200, page()), (409, "conflict".into())], -1),
        (vec![(200, page()), (200, "{}".into())], -1),
    ]
}
