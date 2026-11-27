//! Claim a queued review and capture its saved task in one short transaction.
use crate::storage;
use anyhow::{Result, ensure};
use codetether_goal_core::{
    Task, TaskLog,
    review::{ReviewRecord, ReviewStatus as S},
};

pub(crate) async fn claim(log: &TaskLog, queued: &ReviewRecord) -> Result<(ReviewRecord, Task)> {
    let id = queued.id.clone();
    storage::edit(log, move |state| {
        let old = state
            .reviews
            .get(&id)
            .ok_or_else(|| anyhow::anyhow!("REVIEW_NOT_FOUND"))?;
        ensure!(old.status == S::Queued, "REVIEW_ALREADY_CLAIMED");
        let generation = old
            .lease_generation
            .checked_add(1)
            .ok_or_else(|| anyhow::anyhow!("REVIEW_LEASE_EXHAUSTED"))?;
        let next = codetether_goal_core::review::transition(
            state,
            &id,
            generation,
            S::Running,
            None,
            None,
            None,
            storage::now(),
        )?;
        let task = state
            .tasks
            .get(&next.request.task_id)
            .ok_or_else(|| anyhow::anyhow!("TASK_NOT_FOUND"))?
            .clone();
        Ok(((next.clone(), task), Some(next)))
    })
    .await
}
