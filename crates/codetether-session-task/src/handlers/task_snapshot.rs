//! Commit a reviewed task revision atomically; protected authority stays remote.
use codetether_goal_core::{
    TaskEvent, TaskLog, TaskState,
    review::{LegacyCompletionFence, task_revision},
};
pub(super) async fn commit(
    log: &TaskLog,
    event: TaskEvent,
    revision: u64,
    fence: Option<LegacyCompletionFence>,
) -> anyhow::Result<bool> {
    if log.is_remote() {
        // The service independently selects the task, reviews, and fences its write.
        log.append(&event).await?;
        return Ok(true);
    }
    let log = log.clone();
    tokio::task::spawn_blocking(move || {
        log.transaction_blocking(|events| {
            let TaskEvent::TaskStatus { ref id, .. } = event else {
                anyhow::bail!("TASK_STATUS_REQUIRED");
            };
            let state = TaskState::from_log(events);
            if task_revision(&state, id) != revision {
                return Ok((false, None));
            }
            if let Some(fence) = &fence {
                fence.check(&state)?;
            }
            Ok((true, Some(event)))
        })
    })
    .await?
}
