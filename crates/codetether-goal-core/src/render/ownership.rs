//! Model-visible authority boundary for a delegated goal.

use crate::TaskState;
use std::fmt::Write;

pub(super) fn append(output: &mut String, state: &TaskState) {
    if let Some(owner) = &state.goal_owner {
        let _ = writeln!(
            output,
            "\nDELEGATED GOAL: parent session {} owns this goal.",
            owner.parent_session_id
        );
        output.push_str(
            "The child may only add TODOs and report task progress; it must not edit, replace, or clear the parent's goal.\n\
             Goal completion or blocked status requires independent verifier-gated status updates, not goal edits.\n",
        );
    }
}
