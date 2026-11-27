//! Submit feedback or refresh the viewed goal without discarding a draft.
use crate::tui::app::{
    session_runtime::{SessionSlot, TuiSessionHandle},
    state::App,
};
pub(super) async fn submit(app: &mut App, slot: &mut SessionSlot, runtime: &TuiSessionHandle) {
    match super::correction_save::save(app, slot).await {
        Ok(()) => {
            let id = slot.view().id().to_string();
            crate::tui::app::input::goal_answer::commands::restart(app, &id, runtime);
            app.goal_inspector = None;
            app.blocked_goals.notice = None;
            app.state.status = "Correction saved; resuming the goal".into();
        }
        Err(error) => app.goal_inspector.as_mut().unwrap().notice = error.to_string(),
    }
}
pub(super) async fn refresh(app: &mut App) {
    let panel = app.goal_inspector.as_ref().unwrap();
    let id = panel.session.clone();
    let draft = panel.correction.clone();
    super::open(app, &id).await;
    app.goal_inspector.as_mut().unwrap().correction = draft;
}
