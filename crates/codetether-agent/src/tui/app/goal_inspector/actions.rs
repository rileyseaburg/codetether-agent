//! Confirm the viewed session and revision before calling human APIs.
use crate::tui::app::{
    session_runtime::{SessionSlot, TuiSessionHandle},
    state::App,
};
use codetether_goal_core::{GoalEdit, GoalEditAction};

pub(super) async fn apply(app: &mut App, slot: &SessionSlot, runtime: &TuiSessionHandle) {
    let Some(panel) = app.goal_inspector.as_ref() else {
        return;
    };
    let (Some(goal), Some(action)) = (&panel.goal, panel.pending) else {
        return;
    };
    let id = panel.session.clone();
    let request = GoalEdit {
        goal_id: goal.id.clone(),
        updated_at: goal.last_updated_at,
        action,
        objective: None,
        success_criteria: None,
        forbidden: None,
        token_budget: None,
    };
    let result = super::save::save(slot, &id, request).await;
    match result {
        Ok(()) => {
            if matches!(action, GoalEditAction::Resume) {
                crate::tui::app::input::goal_answer::commands::restart(app, &id, runtime);
            }
            super::open(app, &id).await;
            app.goal_inspector.as_mut().unwrap().notice =
                "Status saved through the human controller.".into();
        }
        Err(error) => {
            let panel = app.goal_inspector.as_mut().unwrap();
            panel.pending = None;
            panel.notice = format!("Not saved: {error}. Press F5 to refresh.");
        }
    }
}
