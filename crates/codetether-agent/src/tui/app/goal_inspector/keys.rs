//! Inspector keyboard interception, followed by the existing goal editor.
use crate::tui::app::{
    session_runtime::{SessionSlot, TuiSessionHandle},
    state::App,
};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

pub(crate) async fn handle(
    app: &mut App,
    slot: &mut SessionSlot,
    runtime: &TuiSessionHandle,
    key: KeyEvent,
) -> bool {
    if app.goal_inspector.is_none() {
        if super::opening::requested(app, key) {
            super::open(app, slot.view().id()).await;
            return true;
        }
        return crate::tui::app::input::goal_answer::editor::handle(app, slot, runtime, key).await;
    }
    if key.modifiers.contains(KeyModifiers::CONTROL) && matches!(key.code, KeyCode::Char('c' | 'q'))
    {
        app.goal_inspector = None;
        return false;
    }
    if super::correction::handle(app, slot, runtime, key).await {
        return true;
    }
    let panel = app.goal_inspector.as_mut().unwrap();
    match key.code {
        KeyCode::Esc if panel.pending.is_some() => panel.pending = None,
        KeyCode::Esc | KeyCode::F(8) => app.goal_inspector = None,
        KeyCode::F(5) => {
            let id = panel.session.clone();
            super::open(app, &id).await;
        }
        KeyCode::Enter if panel.pending.is_some() => {
            super::actions::apply(app, slot, runtime).await
        }
        _ => super::controls::handle(panel, key.code),
    }
    app.state.needs_redraw = true;
    true
}
