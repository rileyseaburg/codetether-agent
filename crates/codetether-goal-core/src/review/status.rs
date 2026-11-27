//! Durable states of an independent task review.

/// Review lifecycle, distinct from the task's own status.
///
/// Active states are Queued, Running, and Finalizing. Passed, Failed,
/// Unavailable, Cancelled, and Stale are terminal and cannot be reopened.
/// # Examples
/// ```
/// use codetether_goal_core::review::ReviewStatus;
/// let state = ReviewStatus::Queued;
/// assert!(matches!(state, ReviewStatus::Queued));
/// assert!(state.is_active());
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewStatus {
    /// Durably admitted, without a running worker.
    Queued,
    /// Claimed by a fenced worker.
    Running,
    /// Worker is preparing its final verdict.
    Finalizing,
    /// Verified and atomically committed as task completion.
    Passed,
    /// Independent verification found unmet requirements.
    Failed,
    /// Execution could not establish a verdict.
    Unavailable,
    /// Review was explicitly cancelled.
    Cancelled,
    /// Task or input assumptions no longer match.
    Stale,
}
impl ReviewStatus {
    /// Whether this state reserves the task's active review slot.
    pub fn is_active(self) -> bool {
        matches!(self, Self::Queued | Self::Running | Self::Finalizing)
    }
}
