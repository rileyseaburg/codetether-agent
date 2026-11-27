//! Transition graph, task fencing, and deadline checks.
use super::{ReviewRecord, ReviewStatus as S, task_revision};
use crate::{SessionTaskStatus, TaskState};
use anyhow::{Result, ensure};

pub(super) fn check(state: &TaskState, old: &ReviewRecord, next: S, now: i64) -> Result<()> {
    let allowed = match old.status {
        S::Queued => matches!(next, S::Running | S::Cancelled | S::Unavailable | S::Stale),
        S::Running => true,
        S::Finalizing => matches!(
            next,
            S::Finalizing | S::Passed | S::Failed | S::Unavailable | S::Cancelled | S::Stale
        ),
        S::Passed | S::Failed | S::Unavailable | S::Cancelled | S::Stale => false,
    };
    ensure!(allowed, "REVIEW_INVALID_TRANSITION");
    ensure!(
        now >= old.updated_at_ms && now >= old.requested_at_ms,
        "REVIEW_TIME_REVERSED"
    );
    if matches!(next, S::Cancelled | S::Unavailable | S::Stale) {
        return Ok(());
    }
    ensure!(now < old.request.deadline_ms, "REVIEW_DEADLINE_EXCEEDED");
    ensure!(
        old.request.expected_revision == task_revision(state, &old.request.task_id)
            && old.request.expected_revision < u64::MAX,
        "REVIEW_STALE_TASK"
    );
    let task = state
        .tasks
        .get(&old.request.task_id)
        .ok_or_else(|| anyhow::anyhow!("TASK_NOT_FOUND"))?;
    ensure!(
        !matches!(
            task.status,
            SessionTaskStatus::Done | SessionTaskStatus::Cancelled
        ),
        "REVIEW_TASK_TERMINAL"
    );
    Ok(())
}
