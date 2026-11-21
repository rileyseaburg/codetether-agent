//! Text insertion, deletion, and submission helpers for [`super::RelayDraft`].

use super::{
    Focus, RelayDraft,
    cursor::{next_boundary, prev_boundary},
};

impl RelayDraft {
    pub(super) fn insert_normalized(&mut self, text: &str) {
        self.focus = Focus::Response;
        let normalized = text.replace("\r\n", "\n").replace('\r', "\n");
        let pos = self.cursor.min(self.response.len());
        self.response.insert_str(pos, &normalized);
        self.cursor = pos + normalized.len();
    }

    pub(super) fn backspace(&mut self) {
        self.focus = Focus::Response;
        if self.cursor == 0 || self.response.is_empty() {
            return;
        }
        let prev = prev_boundary(&self.response, self.cursor);
        self.response.replace_range(prev..self.cursor, "");
        self.cursor = prev;
    }

    pub(super) fn delete(&mut self) {
        self.focus = Focus::Response;
        if self.cursor >= self.response.len() {
            return;
        }
        let next = next_boundary(&self.response, self.cursor);
        self.response.replace_range(self.cursor..next, "");
    }

    pub(super) fn clear_response(&mut self) {
        self.focus = Focus::Response;
        self.response.clear();
        self.cursor = 0;
        self.status = "Cleared response input".into();
    }

    pub(super) fn try_submit(&mut self) -> Option<String> {
        if self.response.trim().is_empty() {
            self.focus = Focus::Response;
            self.status = "Paste the AI's response before submitting".into();
            return None;
        }
        Some(self.response.clone())
    }
}
