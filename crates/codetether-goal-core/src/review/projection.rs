//! Project a historical verdict against one current authoritative task state.
use super::{ReviewRecord, ReviewStatus, task_revision};
use crate::{SessionTaskStatus, TaskState};
use codetether_task_store_client::{Completion, ReviewProtocol, ReviewResult};

/// Separate durable review history from current verified task completion.
/// # Arguments
/// `state` is the current journal projection; `record` belongs to that journal.
/// # Returns
/// A versioned result; a reopened task never inherits its old passing verdict.
/// # Errors
/// Returns an error if a status cannot be encoded as its wire string.
/// # Examples
/// Use the returned `completion` rather than transport success to decide
/// whether the task can be presented as independently verified.
pub fn project(state: &TaskState, record: &ReviewRecord) -> serde_json::Result<ReviewResult> {
    let task = state.tasks.get(&record.request.task_id);
    let revision = task_revision(state, &record.request.task_id);
    let current_pass = record.status == ReviewStatus::Passed
        && record.request.expected_revision.checked_add(1) == Some(revision)
        && task.is_some_and(|task| task.status == SessionTaskStatus::Done);
    let completion = if current_pass {
        Completion::Complete
    } else if record.status.is_active() {
        Completion::Pending
    } else {
        Completion::NotComplete
    };
    Ok(ReviewResult {
        protocol: ReviewProtocol::V2,
        completion,
        review_id: record.id.clone(),
        request_id: record.request.request_id.clone(),
        task_id: record.request.task_id.clone(),
        review_state: status(&record.status)?,
        report: record.report.clone(),
        task_status: task.map(|task| status(&task.status)).transpose()?,
        task_revision: revision,
        reviewed_task_revision: record.request.expected_revision,
        retry_after_ms: 1000,
        observation: codetether_task_store_client::ReviewObservation {
            requested_at_ms: Some(record.requested_at_ms),
            updated_at_ms: Some(record.updated_at_ms),
            deadline_ms: Some(record.request.deadline_ms),
            ..Default::default()
        },
    })
}

fn status(value: &impl serde::Serialize) -> serde_json::Result<String> {
    serde_json::from_value(serde_json::to_value(value)?)
}
