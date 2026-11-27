//! Validate every replayed transition before atomically applying its effects.
use super::{
    REVIEW_SCHEMA_VERSION, ReviewEvent, ReviewRecord, ReviewStatus, admit, advance, transition,
};
use crate::{SessionTaskStatus, TaskState};

pub(crate) fn apply(state: &mut TaskState, event: &ReviewEvent) {
    if event.schema_version != REVIEW_SCHEMA_VERSION {
        state.review_errors.push("unsupported review schema".into());
        return;
    }
    let record = &event.record;
    if state.reviews.get(&record.id) == Some(record) {
        return;
    }
    let expected = expected(state, record);
    if expected.as_ref().ok() != Some(record) {
        state
            .review_errors
            .push(format!("invalid review transition: {}", record.id));
        return;
    }
    if record.status == ReviewStatus::Passed {
        let Some(task) = state.tasks.get_mut(&record.request.task_id) else {
            return;
        };
        task.status = SessionTaskStatus::Done;
        task.last_note = Some(format!(
            "Verified by {}: {}",
            record.verifier.as_deref().unwrap_or_default(),
            record.report.as_deref().unwrap_or_default()
        ));
        advance(state, &record.request.task_id);
    }
    state.reviews.insert(record.id.clone(), record.clone());
}

fn expected(state: &TaskState, next: &ReviewRecord) -> anyhow::Result<ReviewRecord> {
    if state.reviews.contains_key(&next.id) {
        transition(
            state,
            &next.id,
            next.lease_generation,
            next.status,
            next.input_digest.clone(),
            next.report.clone(),
            next.verifier.clone(),
            next.updated_at_ms,
        )
    } else {
        admit(state, &next.request, next.requested_at_ms)
    }
}
