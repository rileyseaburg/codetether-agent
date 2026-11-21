//! Modal layout for a pending Human Relay dialog.

use super::{super::runtime, footer, header, prompt_pane, response_pane};
use ratatui::{
    Frame,
    layout::{Constraint, Layout, Margin},
    style::Stylize,
    widgets::{Block, Clear},
};

/// Render the Human Relay modal if `session_id` has a pending request.
pub fn render_pending(frame: &mut Frame, session_id: Option<&str>) {
    let Some(id) = session_id else {
        return;
    };
    let Some(draft) = runtime::pending(id) else {
        return;
    };
    let area = frame.area().inner(Margin::new(2, 1));
    let title = " Human Relay — Copy Prompt to Web AI & Paste Response "
        .cyan()
        .bold();
    let block = Block::bordered().title(title);
    let inner = block.inner(area);
    frame.render_widget(Clear, area);
    frame.render_widget(block, area);
    let rows = Layout::vertical([
        Constraint::Length(2),
        Constraint::Percentage(42),
        Constraint::Min(5),
        Constraint::Length(2),
    ])
    .split(inner);
    header::render(frame, rows[0], &draft);
    prompt_pane::render(frame, rows[1], &draft);
    response_pane::render(frame, rows[2], &draft);
    footer::render(frame, rows[3], &draft);
}
