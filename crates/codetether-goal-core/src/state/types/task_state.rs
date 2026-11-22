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
    /// Durable parent ownership, absent for ordinary or legacy goal snapshots.
    /// Only accepted goal replacement or clearing releases this ownership.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub goal_owner: Option<crate::GoalAssignment>,
    /// User-question hold; approval grants cannot release it.
    pub answer_review: Option<AnswerReview>,
    /// Tasks indexed by stable task identifier.
    pub tasks: BTreeMap<String, Task>,
}
