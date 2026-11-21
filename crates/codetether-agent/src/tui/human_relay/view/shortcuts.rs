//! Modified-key shortcuts (`Ctrl+S`, `Ctrl+Y`, `Ctrl+V`, `Ctrl+F`, `Ctrl+U`, `Alt+Enter`).

use super::super::{RelayAction, runtime};
use crossterm::event::{KeyCode, KeyEvent, KeyModifiers};

pub(super) fn handle_modified(session_id: &str, key: KeyEvent) -> bool {
    if key.modifiers.contains(KeyModifiers::ALT) {
        return match key.code {
            KeyCode::Enter => runtime::act(session_id, RelayAction::Submit),
            KeyCode::Char('c' | 'C') => copy_active_prompt(session_id),
            _ => false,
        };
    }
    if !key.modifiers.contains(KeyModifiers::CONTROL) {
        return false;
    }
    match key.code {
        KeyCode::Char('s' | 'S') | KeyCode::Enter => {
            runtime::act(session_id, RelayAction::Submit);
        }
        KeyCode::Char('y' | 'Y') => {
            copy_active_prompt(session_id);
        }
        KeyCode::Char('f' | 'F') => {
            runtime::act(session_id, RelayAction::TogglePromptMode);
            copy_active_prompt(session_id);
        }
        KeyCode::Char('v' | 'V') => {
            if let Some(text) = crate::tui::clipboard::get_clipboard_text()
                && !text.is_empty()
            {
                runtime::act(session_id, RelayAction::Insert(text));
            }
        }
        KeyCode::Char('u' | 'U') => {
            runtime::act(session_id, RelayAction::ClearResponse);
        }
        _ => {}
    }
    true
}

fn copy_active_prompt(session_id: &str) -> bool {
    let Some(draft) = runtime::pending(session_id) else {
        return false;
    };
    let ok = crate::tui::clipboard::copy_text(draft.active_prompt()).is_ok();
    runtime::act(session_id, RelayAction::MarkCopied(ok))
}
