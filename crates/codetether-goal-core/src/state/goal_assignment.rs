//! Replay durable parent ownership without changing the delegated goal.

use crate::{GoalAssignment, TaskState};

pub(super) fn apply(state: &mut TaskState, owner: &GoalAssignment) {
    if state
        .goal
        .as_ref()
        .is_some_and(|goal| goal.id == owner.goal_id)
    {
        state.goal_owner = Some(owner.clone());
    }
}
