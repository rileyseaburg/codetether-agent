use chrono::Utc;
use codetether_goal_core::{Goal, GoalStatus, TaskState};

pub fn active() -> TaskState {
    let now = Utc::now();
    TaskState {
        goal: Some(Goal {
            id: "g".into(),
            objective: "Deliver feature".into(),
            success_criteria: vec![],
            forbidden: vec![],
            status: GoalStatus::Active,
            token_budget: None,
            tokens_used: 0,
            time_used_seconds: 0,
            turns_used: 0,
            set_at: now,
            last_updated_at: now,
            last_reaffirmed_at: now,
        }),
        ..TaskState::default()
    }
}
