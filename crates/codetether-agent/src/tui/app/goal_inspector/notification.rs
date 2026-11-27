//! Persistent blocked-goal banner; never steals keyboard focus.
use crate::tui::app::state::App;
use ratatui::{
    Frame,
    layout::Rect,
    style::Stylize,
    widgets::{Block, Clear, Paragraph, Wrap},
};

pub(super) fn render(frame: &mut Frame, app: &App) {
    if app.state.approval_waiting
        || app.state.goal_editor.is_some()
        || app.state.approval_edit.is_some()
    {
        return;
    }
    let Some((session, objective)) = &app.blocked_goals.notice else {
        return;
    };
    if app.state.session_id.as_ref() != Some(session) {
        return;
    }
    let area = frame.area();
    let height = area.height.min(4);
    let banner = Rect::new(area.x, area.y, area.width, height);
    frame.render_widget(Clear, banner);
    frame.render_widget(
        Paragraph::new(format!(
            "{objective}\nF8: review blocker · resume · correct agent · change status"
        ))
        .yellow()
        .wrap(Wrap { trim: true })
        .block(Block::bordered().title(" Goal blocked ")),
        banner,
    );
}
