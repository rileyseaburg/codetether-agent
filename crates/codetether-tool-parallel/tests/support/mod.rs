pub mod execution;
pub mod session;
pub mod tool;
use serde_json::json;
pub fn calls() -> Vec<(String, String, serde_json::Value)> {
    vec![
        ("slow".into(), "read".into(), json!({"hang": true})),
        ("fast".into(), "read".into(), json!({})),
    ]
}
