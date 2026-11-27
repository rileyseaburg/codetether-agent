//! Persist a parent stop through the same cancellation path as explicit requests.
use crate::{Coordinator, control};
use codetether_goal_core::{TaskLog, review::ReviewRecord};

impl Coordinator {
    pub(crate) async fn wait_for_parent(
        &self,
        log: &TaskLog,
        record: &ReviewRecord,
    ) -> anyhow::Result<()> {
        let Some(control) = control::bound(&record.request.session_id)? else {
            return std::future::pending().await;
        };
        control.cancelled().await;
        self.cancel(log, &record.id).await?;
        Ok(())
    }
}
