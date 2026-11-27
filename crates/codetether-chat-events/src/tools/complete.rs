//! Tool-call complete event.

use super::View;
use codetether_chat_model::{ChatMessage, MessageType};
use codetether_task_store_client::ReviewNotice;
use codetether_util::preview_chars::truncate_preview;

/// Apply tool-event presentation through frontend state bindings.
/// # Arguments
/// Receives frontend state and owned tool-event data.
/// # Returns
/// Applies timing, message and status effects in order.
/// # Examples
/// ```no_run
/// # async fn example(view: &mut impl codetether_chat_events::tools::View) {
/// let _ = codetether_chat_events::tools::complete(view, String::new(), String::new(), true, 0);
/// # }
/// ```
pub fn complete(
    view: &mut impl View,
    name: String,
    output: String,
    success: bool,
    duration_ms: u64,
) {
    view.reset_tool_preview_scroll();
    let notice = ReviewNotice::from_tool_output(&name, &output, success);
    let summary = notice
        .as_ref()
        .map(|notice| notice.summary.clone())
        .unwrap_or_else(|| format!("{name}: {}", truncate_preview(&output, 600)));
    view.messages().push(ChatMessage::new(
        MessageType::ToolResult {
            name: name.clone(),
            output: codetether_chat_model::payload::tool_output(&output),
            success,
            duration_ms: Some(duration_ms),
        },
        summary,
    ));
    view.note_tool_completed(name.clone(), duration_ms, success);
    let status = notice.map(|notice| notice.summary).unwrap_or_else(|| {
        super::completion_status::text(view, &name, success, duration_ms, &output)
    });
    view.set_status(status);
    view.scroll_to_bottom();
}
