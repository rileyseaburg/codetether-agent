//! Opening shortcuts use the retained session view even during a running turn.
use crate::tui::{app::state::App, models::ViewMode};
use crossterm::event::{KeyCode, KeyEvent};

pub(super) fn requested(app: &App, key: KeyEvent) -> bool {
    key.modifiers.is_empty()
        && (key.code == KeyCode::F(8)
            || (key.code == KeyCode::Enter
                && app.state.view.mode == ViewMode::Settings
                && app.state.settings_panel.selected == 0
                && app.state.goal_editor.is_none()
                && app.state.approval_edit.is_none()))
}
