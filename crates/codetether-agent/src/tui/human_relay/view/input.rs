//! Keyboard and bracketed-paste dispatch for the Human Relay modal.

use super::{
    super::{RelayAction, runtime},
    plain_keys::map_plain_key,
    shortcuts,
};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

/// Dispatch a key event to the active Human Relay modal, if open.
///
/// Leaves `Ctrl+C` and `Ctrl+Q` unhandled so global turn-cancel and quit work.
pub fn handle_key(
    session_id: Option<&str>,
    key: KeyEvent,
    on_redraw: impl FnOnce(),
    on_activity: impl FnOnce(),
) -> bool {
    let Some(id) = session_id else {
        return false;
    };
    if runtime::pending(id).is_none() {
        return false;
    }
    if key.modifiers.contains(KeyModifiers::CONTROL) && matches!(key.code, KeyCode::Char('c' | 'q'))
    {
        return false;
    }
    on_redraw();
    if shortcuts::handle_modified(id, key) {
        on_activity();
        return true;
    }
    if let Some(action) = map_plain_key(key) {
        runtime::act(id, action);
    } else if key.code == KeyCode::Esc {
        runtime::dismiss(id);
    }
    on_activity();
    true
}

/// Append bracketed terminal paste directly into the response box.
pub fn paste(session_id: Option<&str>, text: &str) -> bool {
    let Some(id) = session_id else {
        return false;
    };
    runtime::act(id, RelayAction::Insert(text.to_string()))
}
