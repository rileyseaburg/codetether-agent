//! Validate immutable task identity and independently review completion.
use crate::Reviewer;
use anyhow::Result;
use codetether_goal_core::{TaskEvent, TaskState};
#[path = "validation_task.rs"]
mod task;

pub(super) fn validate(
    state: &TaskState,
    event: &mut TaskEvent,
    reviewer: &impl Reviewer,
) -> Result<()> {
    match event {
        TaskEvent::TaskReview(_) => anyhow::bail!("review events are service-owned"),
        TaskEvent::GoalUsage(_) => anyhow::bail!("usage observations are owner-issued"),
        TaskEvent::TaskAdded {
            id,
            content,
            parent_id,
            ..
        } => task::add(state, id, content, parent_id)?,
        TaskEvent::TaskStatus {
            id, status, note, ..
        } => task::status(state, id, status, note, reviewer)?,
        // Goal governance shares the journal; these events cannot rewrite tasks.
        TaskEvent::GoalSet { .. }
        | TaskEvent::GoalRuntime(_)
        | TaskEvent::GoalAssigned(_)
        | TaskEvent::GoalStatusChecked(_)
        | TaskEvent::GoalEdited(_)
        | TaskEvent::AnswerReview(_)
        | TaskEvent::GoalReaffirmed(_)
        | TaskEvent::GoalCleared { .. }
        | TaskEvent::DriftDetected(_) => {}
    }
    Ok(())
}
