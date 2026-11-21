//! Editable state for an open Human Relay dialog.

pub use super::modes::{Focus, PromptMode};

/// Snapshot of an open Human Relay interaction.
///
/// # Examples
/// ```rust
/// use codetether_agent::tui::human_relay::RelayDraft;
/// let draft = RelayDraft::new("turn".into(), "full".into(), true);
/// assert_eq!(draft.active_prompt(), "turn");
/// ```
#[derive(Debug, Clone)]
pub struct RelayDraft {
    pub(crate) delta_prompt: String,
    pub(crate) full_prompt: String,
    pub(crate) mode: PromptMode,
    pub(crate) focus: Focus,
    pub(crate) prompt_scroll: u16,
    pub(crate) response: String,
    pub(crate) cursor: usize,
    pub(crate) status: String,
}

impl RelayDraft {
    /// Construct a new draft focused on the response input box.
    pub fn new(delta_prompt: String, full_prompt: String, copied: bool) -> Self {
        let status = if copied {
            "✓ Copied prompt to clipboard — paste into ChatGPT / Web AI".into()
        } else {
            "Press Ctrl+Y to copy prompt, then paste into ChatGPT / Web AI".into()
        };
        Self {
            delta_prompt,
            full_prompt,
            mode: PromptMode::LatestTurn,
            focus: Focus::Response,
            prompt_scroll: 0,
            response: String::new(),
            cursor: 0,
            status,
        }
    }

    /// Return the currently selected prompt text.
    pub fn active_prompt(&self) -> &str {
        match self.mode {
            PromptMode::LatestTurn => &self.delta_prompt,
            PromptMode::FullContext => &self.full_prompt,
        }
    }
}
