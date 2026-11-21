//! TUI-facing inspection, editing, and dismissal of a pending Human Relay dialog.

use super::{
    super::{RelayAction, RelayDraft, RelayError},
    store::lock,
};

/// Return a snapshot of the active Human Relay draft for `session`, if open.
pub fn pending(session: &str) -> Option<RelayDraft> {
    lock()
        .get(session)
        .filter(|p| p.reply.is_some())
        .map(|p| p.draft.clone())
}

/// Whether `session_id` currently has an unanswered Human Relay modal open.
pub fn waiting(session_id: Option<&str>) -> bool {
    session_id.is_some_and(|id| pending(id).is_some())
}

/// Apply an action to the active Human Relay draft for `session`.
pub fn act(session: &str, action: RelayAction) -> bool {
    let mut pending = lock();
    let Some(entry) = pending.get_mut(session).filter(|p| p.reply.is_some()) else {
        return false;
    };
    if let Some(response) = entry.draft.apply(action)
        && let Some(reply) = entry.reply.take()
    {
        let _ = reply.send(Ok(response));
    }
    true
}

/// Dismiss the active Human Relay dialog for `session` as cancelled.
pub fn dismiss(session: &str) -> bool {
    let reply = lock().get_mut(session).and_then(|p| p.reply.take());
    let Some(reply) = reply else {
        return false;
    };
    let _ = reply.send(Err(RelayError::Cancelled));
    true
}
