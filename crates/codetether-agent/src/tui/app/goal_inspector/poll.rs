//! Bounded journal polling also notices goals blocked before this TUI opened.
use crate::tui::app::state::App;
use std::time::{Duration, Instant};

pub(crate) async fn poll(app: &mut App) {
    let Some(id) = app.state.session_id.clone() else {
        return;
    };
    if app
        .blocked_goals
        .checked
        .as_ref()
        .is_some_and(|(session, at)| session == &id && at.elapsed() < Duration::from_secs(1))
    {
        return;
    }
    app.blocked_goals.checked = Some((id.clone(), Instant::now()));
    if let Ok(state) = crate::session::tasks::runtime::answer_review::read(&id) {
        let previous = app.blocked_goals.notice.clone();
        if app.blocked_goals.observe(&id, state.goal.as_ref()) {
            app.state.status = "Goal blocked — F8 to review, resume, or correct the agent".into();
        }
        app.state.needs_redraw |= previous != app.blocked_goals.notice;
    }
}
