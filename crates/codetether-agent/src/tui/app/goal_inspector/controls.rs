//! Non-submitting inspector controls.
use super::Panel;
use codetether_goal_core::GoalEditAction;
use crossterm::event::KeyCode;
pub(super) fn handle(panel: &mut Panel, code: KeyCode) {
    match code {
        KeyCode::Char('r') if panel.goal.is_some() => panel.pending = Some(GoalEditAction::Resume),
        KeyCode::Char('d') if panel.goal.is_some() => {
            panel.pending = None;
            panel.scroll = 0;
            panel.correction = Some(String::new());
        }
        KeyCode::Char('p') if panel.goal.is_some() => panel.pending = Some(GoalEditAction::Pause),
        KeyCode::Char('c') if panel.goal.is_some() => {
            panel.pending = Some(GoalEditAction::ForceComplete)
        }
        KeyCode::Up => panel.scroll = panel.scroll.saturating_sub(1),
        KeyCode::Down => panel.scroll = panel.scroll.saturating_add(1),
        KeyCode::PageUp => panel.scroll = panel.scroll.saturating_sub(10),
        KeyCode::PageDown => panel.scroll = panel.scroll.saturating_add(10),
        KeyCode::Home => panel.scroll = 0,
        _ => {}
    }
}
