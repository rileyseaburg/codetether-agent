//! Read-only scrollable prompt preview pane.

use super::super::{Focus, RelayDraft};
use ratatui::{
    Frame,
    layout::Rect,
    style::Stylize,
    widgets::{Block, Paragraph, Wrap},
};

pub(super) fn render(frame: &mut Frame, area: Rect, draft: &RelayDraft) {
    let prompt = draft.active_prompt();
    let title = format!(
        " Prompt to Copy ({} chars) — Ctrl+Y Copy · Ctrl+F Turn/Full ",
        prompt.len()
    );
    let block = if draft.focus == Focus::Prompt {
        Block::bordered().cyan().title(title.cyan().bold())
    } else {
        Block::bordered().dim().title(title.dim())
    };
    let widget = Paragraph::new(prompt)
        .block(block)
        .wrap(Wrap { trim: false })
        .scroll((draft.prompt_scroll, 0));
    frame.render_widget(widget, area);
}
