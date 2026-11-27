//! Waiting is asynchronous; queue inspection and grants never hold a lock across await.
use super::{FairSlots, Permit, guard::Ticket};
impl FairSlots {
    pub(crate) async fn acquire(&self, session: &str) -> anyhow::Result<Permit> {
        let id = self
            .0
            .state
            .lock()
            .map_err(|_| anyhow::anyhow!("REVIEW_SCHEDULER_POISONED"))?
            .register(session)?;
        let mut ticket = Ticket {
            owner: self.0.clone(),
            id,
            granted: false,
        };
        loop {
            // Register before inspecting state so a concurrent release cannot
            // notify between the check and the wait and leave capacity stranded.
            let notified = self.0.changed.notified();
            tokio::pin!(notified);
            notified.as_mut().enable();
            let granted = self
                .0
                .state
                .lock()
                .map_err(|_| anyhow::anyhow!("REVIEW_SCHEDULER_POISONED"))?
                .grant(id);
            if granted {
                ticket.granted = true;
                self.0.changed.notify_waiters();
                return Ok(Permit(self.0.clone()));
            }
            notified.await;
        }
    }
}
