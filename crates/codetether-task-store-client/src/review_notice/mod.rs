//! Bounded presentation of negotiated results, never completion authority.
//!
//! [`ReviewNotice::from_tool_output`] separates task completion from transport
//! success for chat and event consumers. Raw replies remain available separately.
mod decode;
mod project;
use crate::Completion;
use serde::Serialize;

/// Advisory interpretation of an authenticated session-task tool response.
///
/// Invalid recognized replies are explicitly unfinished, not transport failures.
/// # Examples
/// Ordinary read-tool output has no notice. A queued v2 reply has a Pending
/// notice even when its transport operation succeeded.
#[derive(Debug, Clone, Serialize)]
pub struct ReviewNotice {
    /// Whether the complete v2 reply was well-formed and internally consistent.
    pub valid: bool,
    /// Current task completion, independent of the tool's success boolean.
    pub completion: Completion,
    /// Durable identity, absent for a malformed or inconsistent reply.
    pub review_id: Option<String>,
    /// Task identity, absent for a malformed or inconsistent reply.
    pub task_id: Option<String>,
    /// Durable review state, never inferred from live telemetry.
    pub review_state: Option<String>,
    /// Bounded plain-text summary without reports, evidence or model output.
    pub summary: String,
}
impl ReviewNotice {
    fn invalid() -> Self {
        Self {
            valid: false,
            completion: Completion::NotComplete,
            review_id: None,
            task_id: None,
            review_state: None,
            summary: "Review response unavailable — task completion not established".into(),
        }
    }
}
