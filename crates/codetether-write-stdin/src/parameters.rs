//! JSON schema advertised for command-session input and polling.

use serde_json::{Value, json};

pub(super) fn schema() -> Value {
    json!({
        "type": "object",
        "properties": {
            "session_id": {"type": "integer", "minimum": 1, "description": "Positive session ID from a still-running exec_command. Never use an exit code."},
            "chars": {"type": "string", "description": "Bytes to write; empty polls without writing. Each result reports elapsed time, bytes seen this poll, and how long the session has been silent."},
            "yield_time_ms": {"type": "integer", "description": "Wait before yielding recent output."},
            "max_output_tokens": {"type": "integer", "description": "Output token budget; defaults to 10000 and is policy-capped."}
        },
        "required": ["session_id"],
        "additionalProperties": false
    })
}

#[test]
fn exit_code_zero_is_not_a_session() {
    assert_eq!(schema()["properties"]["session_id"]["minimum"], 1);
}
