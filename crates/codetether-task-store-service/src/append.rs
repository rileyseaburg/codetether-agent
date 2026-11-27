//! Review outside the journal lock, then conditionally append against task history.
use crate::{Reviewer, validation};
use anyhow::{Result, ensure};
use codetether_goal_core::{TaskEvent, TaskLog, TaskState, review::LegacyCompletionFence};
use codetether_task_store_client::Response;

pub(super) fn append(
    log: &TaskLog,
    mut event: TaskEvent,
    reviewer: &impl Reviewer,
) -> Result<Response> {
    let events = log.read_all_blocking()?;
    let expected = version(&events, &event);
    let state = TaskState::from_log(&events);
    let fence = match &event {
        TaskEvent::TaskStatus { id, status, .. } => {
            LegacyCompletionFence::capture(&state, id, status)?
        }
        _ => None,
    };
    validation::validate(&state, &mut event, reviewer)?;
    log.transaction_blocking(move |latest| {
        ensure!(
            version(latest, &event) == expected,
            "TASK_CHANGED_DURING_REVIEW"
        );
        if let Some(fence) = &fence {
            fence.check(&TaskState::from_log(latest))?;
        }
        Ok((Response::default(), Some(event)))
    })
}

fn version(events: &[TaskEvent], proposed: &TaskEvent) -> usize {
    let id = match proposed {
        TaskEvent::TaskAdded { id, .. } | TaskEvent::TaskStatus { id, .. } => id,
        _ => return 0,
    };
    events
        .iter()
        .filter(|event| match event {
            TaskEvent::TaskAdded { id: other, .. } | TaskEvent::TaskStatus { id: other, .. } => {
                other == id
            }
            _ => false,
        })
        .count()
}
