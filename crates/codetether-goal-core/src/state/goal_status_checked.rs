//! Atomic replay guard for delayed verifier results and escalation decisions.
use crate::{GoalStatus, GoalStatusChecked, TaskState};

pub(super) fn apply(state: &mut TaskState, update: &GoalStatusChecked) {
    if state.answer_review.is_some()
        || (update.status == GoalStatus::Complete && state.has_pending_reviews())
    {
        return;
    }
    let Some(goal) = state.goal.as_mut().filter(|goal| {
        goal.id == update.goal_id && goal.last_updated_at == update.expected_updated_at
    }) else {
        return;
    };
    goal.status = update.status;
    goal.last_updated_at = update.at;
}
