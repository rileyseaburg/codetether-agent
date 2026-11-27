//! Folded goal and task state.

use super::{AnswerReview, Goal, Task};
use std::collections::BTreeMap;

/// Folded view reconstructed by replaying the append-only session task log.
///
/// # Examples
///
/// ```rust
/// use codetether_goal_core::TaskState;
/// let state = TaskState::default();
/// assert!(state.goal.is_none());
/// assert!(state.tasks.is_empty());
/// ```
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub struct TaskState {
    /// Current goal, if one has been set and not cleared.
    pub goal: Option<Goal>,
    /// Incurred usage and retry keys retained even after the original goal ends.
    #[serde(default)]
    pub usage: crate::usage::UsageLedger,
    /// Durable parent ownership, absent for ordinary or legacy goal snapshots.
    /// Only accepted goal replacement or clearing releases this ownership.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub goal_owner: Option<crate::GoalAssignment>,
    /// User-question hold; approval grants cannot release it.
    pub answer_review: Option<AnswerReview>,
    /// Tasks indexed by stable task identifier.
    pub tasks: BTreeMap<String, Task>,
    /// Independent review records, including immutable terminal results.
    #[serde(default)]
    pub reviews: BTreeMap<String, crate::review::ReviewRecord>,
    /// Per-task event revisions used to fence stale completion attempts.
    #[serde(default)]
    pub task_revisions: BTreeMap<String, u64>,
    /// Invalid review transitions encountered during replay; writes must fail closed.
    #[serde(default)]
    pub review_errors: Vec<String>,
}
