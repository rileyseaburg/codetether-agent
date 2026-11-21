//! Editable multi-line response box with auto-scroll and terminal cursor.

use super::{
    super::{Focus, RelayDraft},
    coords::cursor_coords,
};
use ratatui::{
    Frame,
    layout::{Position, Rect},
    style::Stylize,
    widgets::{Block, Paragraph, Wrap},
};

pub(super) fn render(frame: &mut Frame, area: Rect, draft: &RelayDraft) {
    let title = format!(
        " Please enter AI's response ({} chars) ",
        draft.response.len()
    );
    let focused = draft.focus == Focus::Response;
    let block = if focused {
        Block::bordered().cyan().title(title.cyan().bold())
    } else {
        Block::bordered().dim().title(title.dim())
    };
    let inner = block.inner(area);
    frame.render_widget(block, area);
    if inner.width == 0 || inner.height == 0 {
        return;
    }
    if draft.response.is_empty() {
        frame.render_widget(
            Paragraph::new("Paste AI's response here (Ctrl+V or terminal paste)...".dim()),
            inner,
        );
        if focused {
            frame.set_cursor_position(Position::new(inner.x, inner.y));
        }
        return;
    }
    let (row, col) = cursor_coords(&draft.response, draft.cursor);
    let scroll_y = row.saturating_sub(inner.height.saturating_sub(1));
    let widget = Paragraph::new(draft.response.as_str())
        .wrap(Wrap { trim: false })
        .scroll((scroll_y, 0));
    frame.render_widget(widget, inner);
    if focused {
        let cx = inner.x + col.min(inner.width.saturating_sub(1));
        let cy = inner.y + row.saturating_sub(scroll_y);
        frame.set_cursor_position(Position::new(cx, cy));
    }
}
