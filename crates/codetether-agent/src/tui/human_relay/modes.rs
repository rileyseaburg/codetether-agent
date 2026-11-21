//! Focus and prompt-selection enums for the Human Relay modal.

/// Active sub-pane inside the Human Relay modal.
///
/// # Examples
/// ```rust
/// use codetether_agent::tui::human_relay::Focus;
/// assert_eq!(Focus::Response.toggle(), Focus::Prompt);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Focus {
    /// Read-only scrollable prompt preview.
    Prompt,
    /// Editable multi-line box for pasting the web AI's reply.
    Response,
}

impl Focus {
    /// Flip focus between the two panes.
    pub fn toggle(self) -> Self {
        match self {
            Self::Prompt => Self::Response,
            Self::Response => Self::Prompt,
        }
    }
}

/// Which prompt variant is displayed and copied to the clipboard.
///
/// # Examples
/// ```rust
/// use codetether_agent::tui::human_relay::PromptMode;
/// assert_eq!(PromptMode::LatestTurn.toggle(), PromptMode::FullContext);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PromptMode {
    /// Roo-style smart prompt: full prompt on turn 1, delta messages thereafter.
    LatestTurn,
    /// Full system instructions, tool schemas, and conversation history.
    FullContext,
}

impl PromptMode {
    /// Toggle between latest-turn and full-context modes.
    pub fn toggle(self) -> Self {
        match self {
            Self::LatestTurn => Self::FullContext,
            Self::FullContext => Self::LatestTurn,
        }
    }
}
