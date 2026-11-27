//! Fold one compound key/charge without changing goal status or budget.
use super::UsageObservation;
use crate::TaskState;

pub(crate) fn apply(state: &mut TaskState, charge: &UsageObservation) {
    match state.check_usage(charge) {
        Ok(false) => return,
        Err(_) => {
            state.usage.invalid = true;
            return;
        }
        Ok(true) => {}
    }
    let recorded = state.usage.goals.entry(charge.goal_id.clone()).or_default();
    recorded.total += charge.tokens;
    recorded
        .executions
        .entry(charge.execution.clone())
        .or_default()
        .insert(charge.sequence, charge.tokens);
    if let Some(goal) = state.goal.as_mut().filter(|goal| goal.id == charge.goal_id) {
        goal.tokens_used += charge.tokens;
        goal.last_updated_at = goal.last_updated_at.max(charge.at);
    }
}

impl TaskState {
    pub(crate) fn apply_usage(&mut self, charge: &UsageObservation) {
        apply(self, charge);
    }
}
