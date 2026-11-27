use codetether_goal_core::{TaskState, review::*};
pub fn update(
    state: &TaskState,
    job: &ReviewRecord,
    lease: u64,
    status: ReviewStatus,
    now: i64,
) -> anyhow::Result<ReviewRecord> {
    transition(state, &job.id, lease, status, None, None, None, now)
}

pub fn passed(state: &TaskState, record: &ReviewRecord) -> ReviewRecord {
    transition(
        state,
        &record.id,
        record.lease_generation,
        ReviewStatus::Passed,
        None,
        Some("PASS: checked".into()),
        None,
        30,
    )
    .unwrap()
}
