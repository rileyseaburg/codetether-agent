//! Error types for Human Relay interactions.

use thiserror::Error;

/// Failures when requesting or awaiting a Human Relay response.
///
/// # Examples
/// ```rust
/// use codetether_agent::tui::human_relay::RelayError;
/// let err = RelayError::Cancelled;
/// assert!(err.to_string().contains("cancelled"));
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Error)]
pub enum RelayError {
    /// Called outside an interactive TUI session scope.
    #[error(
        "Human relay requires an interactive TUI chat turn (submit a message in chat rather than headless/synchronous mode)"
    )]
    Unavailable,
    /// Another Human Relay request is already open for this session.
    #[error("A human relay dialog is already open for this session")]
    Busy,
    /// The user dismissed the dialog with Esc or cancelled the turn.
    #[error("Human relay operation cancelled")]
    Cancelled,
}
