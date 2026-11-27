//! Observe durable goal transitions without taking focus from current input.
use codetether_goal_core::{Goal, GoalStatus};
use std::{collections::HashMap, time::Instant};

#[derive(Default)]
pub(crate) struct BlockedGoals {
    pub(super) checked: Option<(String, Instant)>,
    seen: HashMap<String, (String, GoalStatus)>,
    pub(super) notice: Option<(String, String)>,
}

impl BlockedGoals {
    pub(super) fn observe(&mut self, session: &str, goal: Option<&Goal>) -> bool {
        let Some(goal) = goal else {
            self.seen.remove(session);
            self.notice = None;
            return false;
        };
        let next = (goal.id.clone(), goal.status);
        let changed = self.seen.get(session) != Some(&next);
        self.seen.insert(session.into(), next);
        if goal.status == GoalStatus::Blocked {
            self.notice = Some((session.into(), goal.objective.clone()));
        } else {
            self.notice = None;
        }
        changed && goal.status == GoalStatus::Blocked
    }
}
