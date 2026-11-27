//! Capacity waits share the inherited pause gate and original job deadline.
use crate::{Coordinator, control};
use codetether_goal_core::{TaskLog, review::ReviewRecord};
use tokio::sync::OwnedSemaphorePermit;

impl Coordinator {
    pub(crate) async fn run_in_slot(
        &self,
        log: &TaskLog,
        record: &ReviewRecord,
        queued: OwnedSemaphorePermit,
    ) -> anyhow::Result<()> {
        loop {
            control::ready(&record.request.session_id).await?;
            let worker = tokio::select! {
                biased;
                paused = crate::pause_watch::paused(&record.request.session_id) => {
                    paused?;
                    continue;
                }
                worker = self.0.slots.acquire(&record.request.session_id) => worker?,
            };
            if control::bound(&record.request.session_id)?.is_some_and(|c| c.is_paused()) {
                drop(worker);
                continue;
            }
            drop(queued);
            let result = self.execute(log, record).await;
            drop(worker);
            return result;
        }
    }
}
