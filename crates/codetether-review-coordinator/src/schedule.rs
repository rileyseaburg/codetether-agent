//! Schedule each durable identity at most once within an owner.
use crate::Coordinator;
use codetether_goal_core::{TaskLog, review::ReviewRecord};
use tokio::sync::{OwnedSemaphorePermit, watch};
impl Coordinator {
    pub(crate) async fn schedule(
        &self,
        log: &TaskLog,
        record: &ReviewRecord,
        permit: OwnedSemaphorePermit,
    ) -> anyhow::Result<()> {
        crate::control::admit(&record.request.session_id)?;
        let key = (log.path().to_path_buf(), record.id.clone());
        if let std::collections::hash_map::Entry::Vacant(entry) =
            self.0.active.lock().await.entry(key)
        {
            self.begin_progress(record).await;
            let (cancel, receiver) = watch::channel(false);
            entry.insert(cancel);
            self.launch(log.clone(), record.clone(), permit, receiver);
        }
        Ok(())
    }
}
