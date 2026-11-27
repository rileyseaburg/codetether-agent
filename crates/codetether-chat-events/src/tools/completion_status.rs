//! Existing transport-level status text for non-review tool replies.
use super::View;
use codetether_util::preview_chars::truncate_preview;
pub(super) fn text(
    view: &impl View,
    name: &str,
    success: bool,
    duration_ms: u64,
    output: &str,
) -> String {
    if !success
        && let Some(status) =
            super::approval_hint::status_text(name, output, || view.approval_guidance())
    {
        return status;
    }
    if !success && let Some(status) = super::block_hint::status_text(name, output) {
        return status;
    }
    let mark = if success { "✓" } else { "✗" };
    let preview = truncate_preview(&output.replace('\n', " "), 80);
    format!("{mark} {name} finished in {duration_ms}ms — {preview}")
}
