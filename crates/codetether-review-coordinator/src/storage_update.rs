//! Fenced review transitions, kept separate from measured transaction plumbing.
use crate::storage::{edit, now};
use anyhow::Result;
use codetether_goal_core::{TaskLog, review::ReviewRecord};
pub(crate) async fn update(
    log: &TaskLog,
    record: &ReviewRecord,
    status: codetether_goal_core::review::ReviewStatus,
    input: Option<String>,
    report: Option<String>,
    verifier: Option<String>,
) -> Result<ReviewRecord> {
    let record = record.clone();
    edit(log, move |state| {
        let next = codetether_goal_core::review::transition(
            state,
            &record.id,
            record.lease_generation,
            status,
            input,
            report,
            verifier,
            now(),
        )?;
        Ok((next.clone(), Some(next)))
    })
    .await
}
