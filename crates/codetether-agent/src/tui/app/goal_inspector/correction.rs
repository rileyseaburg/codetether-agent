//! Text entry for human feedback; pasted text never executes a status action.
use crate::tui::app::{
    session_runtime::{SessionSlot, TuiSessionHandle},
    state::App,
};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

pub(super) async fn handle(
    app: &mut App,
    slot: &mut SessionSlot,
    runtime: &TuiSessionHandle,
    key: KeyEvent,
) -> bool {
    let Some(panel) = app.goal_inspector.as_mut() else {
        return false;
    };
    let Some(text) = panel.correction.as_mut() else {
        return false;
    };
    match key.code {
        KeyCode::Esc => panel.correction = None,
        KeyCode::F(5) => super::correction_submit::refresh(app).await,
        KeyCode::Up => panel.scroll = panel.scroll.saturating_sub(1),
        KeyCode::Down => panel.scroll = panel.scroll.saturating_add(1),
        KeyCode::Enter if !key.modifiers.contains(KeyModifiers::SHIFT) => {
            super::correction_submit::submit(app, slot, runtime).await;
        }
        KeyCode::Enter if text.len() < 10_000 => text.push('\n'),
        KeyCode::Backspace => {
            text.pop();
        }
        KeyCode::Char(c)
            if !key
                .modifiers
                .intersects(KeyModifiers::CONTROL | KeyModifiers::ALT)
                && text.len() + c.len_utf8() <= 10_000 =>
        {
            text.push(c)
        }
        _ => {}
    }
    app.state.needs_redraw = true;
    true
}
