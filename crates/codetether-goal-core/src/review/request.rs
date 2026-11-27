//! Immutable description of a requested independent review.

/// Inputs bound by the admission descriptor digest.
///
/// Identity is scoped to `(session_id, request_id)`. A changed payload under
/// that identity is a conflict, not a retry.
/// # Examples
/// ```
/// use codetether_goal_core::review::ReviewRequest;
/// let request = ReviewRequest {
///     request_id: "r1".into(), task_id: "t1".into(), expected_revision: 1,
///     evidence: "test results".into(), workspace: "/repo".into(),
///     policy: "v2".into(), deadline_ms: 1000, session_id: "s1".into(),
/// };
/// assert_eq!(request.expected_revision, 1);
/// ```
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ReviewRequest {
    /// Caller-retained retry identity.
    pub request_id: String,
    /// Existing task to review.
    pub task_id: String,
    /// Task revision observed by the requester.
    pub expected_revision: u64,
    /// Worker evidence for independent verification.
    pub evidence: String,
    /// Canonical workspace selected by the trusted runtime.
    pub workspace: String,
    /// Immutable verifier policy identity.
    pub policy: String,
    /// Absolute UTC deadline in milliseconds.
    pub deadline_ms: i64,
    /// Authenticated owning session, supplied by the runtime.
    pub session_id: String,
}
