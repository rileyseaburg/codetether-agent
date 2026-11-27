//! Task-only schema; goal control belongs to the dedicated goal tools.

use serde_json::{Value, json};

/// JSON schema advertising only work-item operations.
///
/// # Returns
/// Object schema for adding, updating and listing tasks.
///
/// # Examples
/// ```
/// let schema=codetether_session_task::schema_value();
/// assert_eq!(schema["type"],"object");
/// ```
pub fn value() -> Value {
    json!({
        "type": "object",
        "properties": {
            "action": {"type": "string", "enum": [
                "task_add", "task_status", "list"
            ]},
            "id": {"type": "string"},
            "content": {"type": "string", "description": "Saved requirement. For software changes, record the outcome, scope, Given/When/Then acceptance scenarios, assumptions, and validation plan before implementation. Preserve original criteria; use a distinct task for revised scope."},
            "parent_id": {"type": "string"},
            "status": {"type": "string",
                "enum": ["pending", "in_progress", "done", "blocked", "cancelled"]},
            "note": {"type": "string", "description": "Required for done: concrete evidence addressing the saved task, with source paths/tool results and validation limits. An independent verifier must pass before the status changes."}
        },
        "required": ["action"]
    })
}

#[cfg(test)]
#[path = "schema_tests.rs"]
mod tests;
