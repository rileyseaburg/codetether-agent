//! Application adapter for the shared question modal.
use crate::tui::app::state::App;
#[cfg(test)]
use codetether_question::runtime;
pub(super) fn render(frame: &mut ratatui::Frame, app: &App) {
    let id = app.state.session_id.as_deref();
    codetether_question_view::render_pending(frame, id);
    crate::tui::human_relay::view::render_pending(frame, id);
}
#[cfg(test)]
#[path = "question_tests.rs"]
mod tests;
