//! Unmodified key mapping for the Human Relay modal.

use super::super::RelayAction;
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

pub(super) fn map_plain_key(key: KeyEvent) -> Option<RelayAction> {
    match key.code {
        KeyCode::Tab | KeyCode::BackTab => Some(RelayAction::ToggleFocus),
        KeyCode::Up => Some(RelayAction::ScrollUp(1)),
        KeyCode::Down => Some(RelayAction::ScrollDown(1)),
        KeyCode::PageUp => Some(RelayAction::ScrollUp(10)),
        KeyCode::PageDown => Some(RelayAction::ScrollDown(10)),
        KeyCode::Left => Some(RelayAction::Left),
        KeyCode::Right => Some(RelayAction::Right),
        KeyCode::Home => Some(RelayAction::Home),
        KeyCode::End => Some(RelayAction::End),
        KeyCode::Backspace => Some(RelayAction::Backspace),
        KeyCode::Delete => Some(RelayAction::Delete),
        KeyCode::Enter => Some(RelayAction::Insert("\n".into())),
        KeyCode::Char(c) if !key.modifiers.contains(KeyModifiers::ALT) => {
            Some(RelayAction::Insert(c.to_string()))
        }
        _ => None,
    }
}
