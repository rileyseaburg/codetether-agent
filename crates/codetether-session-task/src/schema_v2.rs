//! Explicit v2 schema; retry and revision authority stay out of tool JSON.
use serde_json::{Value, json};

pub(crate) fn value() -> Value {
    let mut schema = crate::schema::value();
    schema["properties"]["action"]["enum"] = json!([
        "task_add",
        "task_status",
        "list",
        "review_status",
        "review_cancel"
    ]);
    schema["properties"]["review_id"] = json!({
        "type": "string",
        "description": "Original review ID, required for review_status/review_cancel."
    });
    schema["properties"]["note"]["description"] = json!(
        "Required evidence for done. Submits independent review, not immediate completion. Inspect completion in the result; pending is unfinished."
    );
    schema
}
