//! Persisted blocker observations use runtime turns, not model-supplied counters.
use codetether_goal_core::TaskEvent;
use codetether_goal_verification::VerdictRecord;
use serde::{Deserialize, Serialize};

pub(super) const KIND: &str = "blocked_observation";
#[derive(Serialize, Deserialize)]
pub(super) struct Observation {
    pub epoch: usize,
    pub turn: u32,
    pub blocker: String,
    pub streak: u32,
}

pub(super) fn epoch(events: &[TaskEvent]) -> usize {
    events
        .iter()
        .rposition(|event| match event {
            TaskEvent::GoalSet { .. }
            | TaskEvent::GoalEdited(_)
            | TaskEvent::GoalCleared { .. }
            | TaskEvent::AnswerReview(_)
            | TaskEvent::GoalStatusChecked(_) => true,
            TaskEvent::GoalRuntime(update) => update.status.is_some() || update.objective.is_some(),
            _ => false,
        })
        .unwrap_or(0)
}

pub(super) fn last<'a>(
    records: &'a [VerdictRecord],
    goal: &str,
) -> Option<(&'a VerdictRecord, Observation)> {
    let record = records
        .iter()
        .rev()
        .find(|r| r.goal_id == goal && r.claimed == KIND)?;
    Some((
        record,
        serde_json::from_str(record.findings.as_deref()?).ok()?,
    ))
}
