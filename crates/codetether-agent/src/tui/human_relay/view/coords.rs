//! Cursor (row, column) computation for the multi-line response pane.

pub(super) fn cursor_coords(text: &str, cursor: usize) -> (u16, u16) {
    let prefix = &text[..cursor.min(text.len())];
    let row = prefix.bytes().filter(|&b| b == b'\n').count() as u16;
    let last_line = prefix.rsplit('\n').next().unwrap_or(prefix);
    let col = last_line.chars().count() as u16;
    (row, col)
}
