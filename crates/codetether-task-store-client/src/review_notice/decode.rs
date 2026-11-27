//! Recognize v2 tool replies without parsing unbounded output or changing legacy text.
use super::ReviewNotice;
use crate::ReviewResult;
use serde_json::Value;

impl ReviewNotice {
    /// Interpret a v2 session-task reply for display, without granting authority.
    /// # Arguments
    /// `name` and `success` are the runtime tool identity and transport outcome;
    /// `output` is its unmodified reply. Only session_task v2 replies are handled.
    /// # Returns
    /// A fail-closed notice for recognized replies, or `None` for ordinary tools
    /// and legacy output. Malformed or inconsistent v2 replies never mean done.
    /// # Examples
    /// A reply containing only the protocol marker yields an invalid NotComplete notice.
    pub fn from_tool_output(name: &str, output: &str, success: bool) -> Option<Self> {
        if name != "session_task" {
            return None;
        }
        let recognizable = output.contains("\"task-review-v2\"");
        if output.len() > 1_048_576 {
            return recognizable.then(Self::invalid);
        }
        let value: Value = match serde_json::from_str(output) {
            Ok(value) => value,
            Err(_) => return recognizable.then(Self::invalid),
        };
        if value.get("protocol").and_then(Value::as_str) != Some("task-review-v2") {
            return None;
        }
        Some(
            serde_json::from_value::<ReviewResult>(value)
                .ok()
                .and_then(|reply| super::project::project(reply, success))
                .unwrap_or_else(Self::invalid),
        )
    }
}
