//! Observe durable fences even when cancellation came from another owner.
use crate::{Coordinator, storage};
use anyhow::Result;
use codetether_goal_core::{
    TaskLog,
    review::{ReviewRecord, ReviewStatus, task_revision},
};
impl Coordinator {
    pub(crate) async fn wait_for_fence(&self, log: &TaskLog, record: &ReviewRecord) -> Result<()> {
        loop {
            tokio::time::sleep(std::time::Duration::from_millis(100)).await;
            let id = record.id.clone();
            let stopped = storage::edit(log, move |state| {
                let current = state
                    .reviews
                    .get(&id)
                    .ok_or_else(|| anyhow::anyhow!("REVIEW_NOT_FOUND"))?;
                if !current.status.is_active() {
                    return Ok((true, None));
                }
                if task_revision(state, &current.request.task_id)
                    != current.request.expected_revision
                {
                    let next = codetether_goal_core::review::transition(
                        state,
                        &id,
                        current.lease_generation,
                        ReviewStatus::Stale,
                        None,
                        Some("task changed during review".into()),
                        None,
                        storage::now(),
                    )?;
                    return Ok((true, Some(next)));
                }
                Ok((false, None))
            })
            .await?;
            if stopped {
                return Ok(());
            }
        }
    }
}
