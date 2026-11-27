//! Distinguish task-review state from transport success in the activity header.
use codetether_task_store_client::{Completion, ReviewNotice};
use ratatui::style::Color;

pub(super) fn for_output(
    name: &str,
    output: &str,
    success: bool,
) -> (&'static str, Color, String) {
    if let Some(notice) = ReviewNotice::from_tool_output(name, output, success) {
        let (icon, color) = match notice.completion {
            Completion::Complete => ("✅ ", Color::Green),
            Completion::Pending => ("◷ ", Color::Yellow),
            Completion::NotComplete => ("! ", Color::Yellow),
        };
        return (icon, color, notice.summary);
    }
    if success {
        ("✅ ", Color::Green, "success".into())
    } else {
        ("❌ ", Color::Red, "error".into())
    }
}