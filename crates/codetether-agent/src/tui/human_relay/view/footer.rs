//! Keybinding hints rendered at the bottom of the Human Relay modal.

use super::super::RelayDraft;
use ratatui::{Frame, layout::Rect, style::Stylize, text::Line, widgets::Paragraph};

pub(super) fn render(frame: &mut Frame, area: Rect, draft: &RelayDraft) {
    let can_submit = !draft.response.trim().is_empty();
    let submit_key = if can_submit {
        "Ctrl+S / Alt+Enter".green().bold()
    } else {
        "Ctrl+S / Alt+Enter".dim()
    };
    let line = Line::from(vec![
        submit_key,
        " Submit  ".dim(),
        "Ctrl+Y".cyan(),
        " Copy Prompt  ".dim(),
        "Ctrl+V".cyan(),
        " Paste  ".dim(),
        "Ctrl+F".cyan(),
        " Turn/Full  ".dim(),
        "Ctrl+U".cyan(),
        " Clear  ".dim(),
        "Tab".cyan(),
        " Focus  ".dim(),
        "Esc".red(),
        " Cancel".dim(),
    ]);
    frame.render_widget(Paragraph::new(line), area);
}
