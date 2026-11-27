//! Confirmation wording distinguishes human decisions from verifier proof.
use codetether_goal_core::GoalEditAction;

pub(super) fn label(action: Option<GoalEditAction>) -> &'static str {
    match action {
        Some(GoalEditAction::Resume) => {
            "Resume this goal? Existing budgets/review holds remain. Enter confirms · Esc cancels"
        }
        Some(GoalEditAction::Pause) => "Pause this goal? Enter confirms · Esc cancels",
        Some(GoalEditAction::ForceComplete) => {
            "Mark complete by HUMAN OVERRIDE (not verifier proof)? Enter confirms · Esc cancels"
        }
        _ => {
            "r Resume · d Correct agent & resume · p Pause · c Mark complete (human override)\n↑↓ / PgUp/PgDn scroll · F5 refresh · Esc close"
        }
    }
}
