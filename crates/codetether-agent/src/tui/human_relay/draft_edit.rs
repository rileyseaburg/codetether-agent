//! State transitions when applying [`RelayAction`] to [`RelayDraft`].

use super::{
    Focus, PromptMode, RelayAction, RelayDraft,
    cursor::{line_end, line_start, move_vertical, next_boundary, prev_boundary},
};

impl RelayDraft {
    /// Apply one UI action, returning `Some(response)` when submitted.
    pub fn apply(&mut self, action: RelayAction) -> Option<String> {
        match action {
            RelayAction::ToggleFocus => self.focus = self.focus.toggle(),
            RelayAction::TogglePromptMode => {
                self.mode = self.mode.toggle();
                self.prompt_scroll = 0;
            }
            RelayAction::MarkCopied(ok) => self.set_copy_status(ok),
            RelayAction::ScrollUp(n) => self.scroll(n, true),
            RelayAction::ScrollDown(n) => self.scroll(n, false),
            RelayAction::Insert(s) => self.insert_normalized(&s),
            RelayAction::Backspace => self.backspace(),
            RelayAction::Delete => self.delete(),
            RelayAction::Left => self.cursor = prev_boundary(&self.response, self.cursor),
            RelayAction::Right => self.cursor = next_boundary(&self.response, self.cursor),
            RelayAction::Home => self.cursor = line_start(&self.response, self.cursor),
            RelayAction::End => self.cursor = line_end(&self.response, self.cursor),
            RelayAction::ClearResponse => self.clear_response(),
            RelayAction::Submit => return self.try_submit(),
        }
        None
    }

    fn set_copy_status(&mut self, ok: bool) {
        let label = match self.mode {
            PromptMode::LatestTurn => "latest-turn prompt",
            PromptMode::FullContext => "full-context prompt",
        };
        self.status = if ok {
            format!("✓ Copied {label} to clipboard")
        } else {
            format!("Clipboard unavailable — could not copy {label}")
        };
    }

    fn scroll(&mut self, lines: u16, up: bool) {
        match self.focus {
            Focus::Prompt if up => self.prompt_scroll = self.prompt_scroll.saturating_sub(lines),
            Focus::Prompt => self.prompt_scroll = self.prompt_scroll.saturating_add(lines),
            Focus::Response => {
                for _ in 0..lines {
                    self.cursor = move_vertical(&self.response, self.cursor, up);
                }
            }
        }
    }
}
