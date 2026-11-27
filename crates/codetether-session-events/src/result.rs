//! Terminal prompt result type.

use serde::{Deserialize, Serialize};

/// Result returned from a prompt run, including step-limit exhaustion.
/// Inspect [`Self::budget_exhausted`] before treating the answer as complete.
///
/// # Examples
///
/// ```
/// use codetether_session_events::SessionResult;
///
/// let result = SessionResult {
///     text: "done".into(),
///     session_id: "session-1".into(),
///     budget_exhausted: false,
/// };
/// assert_eq!(result.text, "done");
/// ```
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SessionResult {
    /// Final assistant text answer.
    pub text: String,
    /// UUID of the session that produced the answer.
    pub session_id: String,
    /// True when the step limit ended this specific run before a final answer.
    /// Older serialized results default to false for backward compatibility.
    #[serde(default)]
    pub budget_exhausted: bool,
}
