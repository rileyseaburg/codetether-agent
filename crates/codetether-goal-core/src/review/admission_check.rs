//! New-request validation, separate from identity and record construction.
use super::{ReviewRequest, task_revision};
use crate::{SessionTaskStatus, TaskState};
use anyhow::{Result, ensure};
pub(super) fn check(state: &TaskState, request: &ReviewRequest, now: i64) -> Result<()> {
    for value in [
        &request.request_id,
        &request.task_id,
        &request.evidence,
        &request.workspace,
        &request.policy,
        &request.session_id,
    ] {
        ensure!(
            !value.trim().is_empty(),
            "REVIEW_INVALID_REQUEST: empty field"
        );
    }
    let task = state
        .tasks
        .get(&request.task_id)
        .ok_or_else(|| anyhow::anyhow!("TASK_NOT_FOUND"))?;
    ensure!(
        !matches!(
            task.status,
            SessionTaskStatus::Done | SessionTaskStatus::Cancelled
        ),
        "REVIEW_TASK_TERMINAL"
    );
    ensure!(
        request.expected_revision == task_revision(state, &request.task_id)
            && request.expected_revision < u64::MAX,
        "REVIEW_STALE_TASK"
    );
    ensure!(
        now >= 0 && now < request.deadline_ms,
        "REVIEW_DEADLINE_EXCEEDED"
    );
    ensure!(
        !state
            .reviews
            .values()
            .any(|record| record.request.task_id == request.task_id && record.status.is_active()),
        "REVIEW_ALREADY_ACTIVE"
    );
    Ok(())
}
