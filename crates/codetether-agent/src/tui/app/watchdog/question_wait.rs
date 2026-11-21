//! Native field projection for shared user-question wait policy.
use crate::tui::app::state::App;
pub(crate) fn tick(app: &mut App) {
    let id = app.state.session_id.as_deref();
    if crate::tui::human_relay::runtime::waiting(id) {
        app.state.needs_redraw = true;
        app.state.watchdog.last_event_at = Some(std::time::Instant::now());
        return;
    }
    codetether_watchdog::interaction::tick(
        id,
        &mut app.state.needs_redraw,
        &mut app.state.watchdog.last_event_at,
    );
}
