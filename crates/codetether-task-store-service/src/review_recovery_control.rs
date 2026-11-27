//! Recover executable jobs only within their authenticated parent allowance.
use crate::ReviewOwner;
use anyhow::{Result, ensure};
use codetether_goal_core::{TaskLog, TaskState, review::ReviewStatus};

impl ReviewOwner {
    pub(super) async fn recover_bound(
        &self,
        uid: u32,
        namespace: &str,
        log: &TaskLog,
    ) -> Result<usize> {
        let state = TaskState::from_log(&log.read_all().await?);
        ensure!(state.review_errors.is_empty(), "REVIEW_INVALID_JOURNAL");
        let now = crate::review_control::now()?;
        let queued: Vec<_> = state
            .reviews
            .values()
            .filter(|record| {
                record.status == ReviewStatus::Queued && record.request.deadline_ms > now
            })
            .collect();
        if queued.is_empty() {
            // Retiring expired/interrupted jobs starts no provider work and
            // must remain possible after their parent control has disappeared.
            return self.coordinator.recover(log).await;
        }
        let parent = self.parent(uid, namespace).await?;
        for record in queued {
            ensure!(
                parent.control.session_id() == Some(record.request.session_id.as_str()),
                "REVIEW_CONTROL_OWNER_MISMATCH"
            );
            ensure!(
                record.request.deadline_ms <= parent.deadline_ms,
                "REVIEW_PARENT_ALLOWANCE_CHANGED"
            );
        }
        // No lease is acquired and no original deadline is renewed here.
        codetether_session_control::usage::scope(
            Some(parent.usage),
            parent.control.scope(self.coordinator.recover(log)),
        )
        .await
    }
}
