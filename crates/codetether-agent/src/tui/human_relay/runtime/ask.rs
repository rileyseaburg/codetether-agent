//! Publish a Human Relay prompt and suspend until the user pastes a reply.

use super::{
    super::{RelayDraft, RelayError},
    SESSION,
    store::{Cleanup, Pending, lock},
};
use tokio::sync::oneshot;

/// Copy `delta_prompt` to clipboard, open the TUI modal, and await user submit.
///
/// # Arguments
/// * `delta_prompt` — Roo-style turn prompt (system+user on turn 1, delta thereafter).
/// * `full_prompt` — Full system, tool, and conversation prompt for fresh chats.
///
/// # Returns
/// Raw response text pasted by the user.
///
/// # Errors
/// Returns [`RelayError::Unavailable`] outside TUI scope, [`RelayError::Busy`]
/// if already open, or [`RelayError::Cancelled`] on Esc/drop.
pub async fn ask(delta_prompt: String, full_prompt: String) -> Result<String, RelayError> {
    let id = SESSION
        .try_with(Clone::clone)
        .map_err(|_| RelayError::Unavailable)?;
    let copied = crate::tui::clipboard::copy_text(&delta_prompt).is_ok();
    let (reply, receive) = oneshot::channel();
    {
        let mut pending = lock();
        if pending.contains_key(&id) {
            return Err(RelayError::Busy);
        }
        pending.insert(
            id.clone(),
            Pending {
                draft: RelayDraft::new(delta_prompt, full_prompt, copied),
                reply: Some(reply),
            },
        );
    }
    let _cleanup = Cleanup(id);
    receive.await.unwrap_or(Err(RelayError::Cancelled))
}
