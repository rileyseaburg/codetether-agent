//! UTF-8 safe cursor movement helpers for the multi-line response buffer.

pub(super) fn prev_boundary(text: &str, cursor: usize) -> usize {
    text[..cursor.min(text.len())]
        .char_indices()
        .next_back()
        .map_or(0, |(idx, _)| idx)
}

pub(super) fn next_boundary(text: &str, cursor: usize) -> usize {
    let clamped = cursor.min(text.len());
    let mut iter = text[clamped..].char_indices();
    let _ = iter.next();
    iter.next().map_or(text.len(), |(off, _)| clamped + off)
}

pub(super) fn line_start(text: &str, cursor: usize) -> usize {
    let clamped = cursor.min(text.len());
    text[..clamped].rfind('\n').map_or(0, |idx| idx + 1)
}

pub(super) fn line_end(text: &str, cursor: usize) -> usize {
    let clamped = cursor.min(text.len());
    text[clamped..]
        .find('\n')
        .map_or(text.len(), |off| clamped + off)
}

pub(super) fn move_vertical(text: &str, cursor: usize, up: bool) -> usize {
    let clamped = cursor.min(text.len());
    let start = line_start(text, clamped);
    let col = text[start..clamped].chars().count();
    if up {
        if start == 0 {
            return 0;
        }
        let prev_end = start - 1;
        let prev_start = line_start(text, prev_end);
        nth_char_byte(text, prev_start, prev_end, col)
    } else {
        let end = line_end(text, clamped);
        if end >= text.len() {
            return text.len();
        }
        let next_start = end + 1;
        let next_end = line_end(text, next_start);
        nth_char_byte(text, next_start, next_end, col)
    }
}

fn nth_char_byte(text: &str, start: usize, end: usize, col: usize) -> usize {
    text[start..end]
        .char_indices()
        .nth(col)
        .map_or(end, |(off, _)| start + off)
}
