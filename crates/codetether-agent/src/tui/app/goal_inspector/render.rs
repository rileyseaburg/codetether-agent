//! Read-only rendering; actions stay visible while evidence scrolls.
use crate::tui::app::state::App;
use ratatui::{
    Frame,
    layout::{Constraint, Layout},
    style::Stylize,
    widgets::{Block, Clear, Paragraph, Wrap},
};

pub(crate) fn render(frame: &mut Frame, app: &App) {
    let Some(panel) = &app.goal_inspector else {
        super::notification::render(frame, app);
        return;
    };
    let area = frame.area();
    frame.render_widget(Clear, area);
    let block = Block::bordered().title(" Goal inspector — F5 refresh · Esc close ");
    let inner = block.inner(area);
    frame.render_widget(block, area);
    let [body, notice, actions] = Layout::vertical([
        Constraint::Min(0),
        Constraint::Length(3),
        Constraint::Length(3),
    ])
    .areas(inner);
    let text = panel.correction.as_ref().map_or_else(|| panel.text.clone(), |text|
        format!("Explain why the blocker is wrong or what changed. Your feedback will be saved as user input before resuming the same goal.\n\n{text}"));
    frame.render_widget(
        Paragraph::new(text)
            .wrap(Wrap { trim: false })
            .scroll((panel.scroll, 0)),
        body,
    );
    frame.render_widget(
        Paragraph::new(panel.notice.as_str())
            .yellow()
            .wrap(Wrap { trim: false }),
        notice,
    );
    let label = panel.correction.as_ref().map_or_else(
        || super::confirmation::label(panel.pending).to_string(),
        |_| {
            "Enter: send & resume · Shift+Enter: newline · ↑↓ scroll · F5 refresh · Esc cancel"
                .into()
        },
    );
    frame.render_widget(
        Paragraph::new(label).cyan().wrap(Wrap { trim: false }),
        actions,
    );
}
