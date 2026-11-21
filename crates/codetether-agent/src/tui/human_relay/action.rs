//! Actions dispatched from the TUI into a pending Human Relay draft.

/// User interaction events handled by [`super::RelayDraft`].
///
/// # Examples
/// ```rust
/// use codetether_agent::tui::human_relay::RelayAction;
/// let action = RelayAction::Submit;
/// assert_eq!(action, RelayAction::Submit);
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RelayAction {
    /// Switch keyboard focus between prompt preview and response editor.
    ToggleFocus,
    /// Toggle between latest-turn delta prompt and full conversation prompt.
    TogglePromptMode,
    /// Record clipboard copy result for status feedback.
    MarkCopied(bool),
    /// Scroll focused pane upward by `n` lines.
    ScrollUp(u16),
    /// Scroll focused pane downward by `n` lines.
    ScrollDown(u16),
    /// Insert text (typed characters, newline, or pasted text) at cursor.
    Insert(String),
    /// Delete character before cursor.
    Backspace,
    /// Delete character at cursor.
    Delete,
    /// Move cursor one character left.
    Left,
    /// Move cursor one character right.
    Right,
    /// Move cursor to start of current line.
    Home,
    /// Move cursor to end of current line.
    End,
    /// Clear the response input buffer.
    ClearResponse,
    /// Submit the pasted AI response if non-empty.
    Submit,
}
