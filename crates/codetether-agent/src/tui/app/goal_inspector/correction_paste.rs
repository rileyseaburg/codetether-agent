//! Bounded paste support for the correction form.
use crate::tui::app::state::App;
pub(crate) fn paste(app: &mut App, value: &str) -> bool {
    let Some(text) = app
        .goal_inspector
        .as_mut()
        .and_then(|p| p.correction.as_mut())
    else {
        return false;
    };
    for c in value
        .chars()
        .filter(|c| !c.is_control() || *c == '\n' || *c == '\t')
    {
        if text.len() + c.len_utf8() > 10_000 {
            break;
        }
        text.push(c);
    }
    app.state.needs_redraw = true;
    true
}
