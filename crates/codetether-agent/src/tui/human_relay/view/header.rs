//! Header banner and status row for the Human Relay modal.

use super::super::{PromptMode, RelayDraft};
use ratatui::{Frame, layout::Rect, style::Stylize, text::Line, widgets::Paragraph};

pub(super) fn render(frame: &mut Frame, area: Rect, draft: &RelayDraft) {
    let mode_tag = match draft.mode {
        PromptMode::LatestTurn => "[Latest Turn]",
        PromptMode::FullContext => "[Full Context]",
    };
    let status_span = if draft.status.starts_with('✓') {
        draft.status.clone().green()
    } else {
        draft.status.clone().yellow()
    };
    let lines = vec![
        Line::from(
            "Please copy the prompt to ChatGPT / Web AI, then paste the AI's response below.".dim(),
        ),
        Line::from(vec![status_span, "  ".into(), mode_tag.cyan().bold()]),
    ];
    frame.render_widget(Paragraph::new(lines), area);
}
