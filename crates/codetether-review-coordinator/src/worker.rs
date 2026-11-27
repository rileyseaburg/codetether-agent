//! Bounded execution outside journal writer locks.
use crate::{Coordinator, storage};
use codetether_goal_core::{
    TaskLog,
    review::{ReviewRecord, ReviewStatus as S},
};
use tokio::sync::{OwnedSemaphorePermit, watch};
impl Coordinator {
    pub(crate) fn launch(
        &self,
        log: TaskLog,
        record: ReviewRecord,
        queued: OwnedSemaphorePermit,
        mut cancel: watch::Receiver<bool>,
    ) {
        let owner = self.clone();
        codetether_session_control::ControlHandle::spawn(async move {
            let deadline = std::time::Duration::from_millis(
                record
                    .request
                    .deadline_ms
                    .saturating_sub(storage::now())
                    .max(0) as u64,
            );
            let work = owner.run_in_slot(&log, &record, queued);
            let result = tokio::select! {
                biased;
                _ = cancel.wait_for(|cancelled| *cancelled) => Ok(Ok(())),
                result = owner.wait_for_parent(&log, &record) => Ok(result),
                result = owner.wait_for_fence(&log, &record) => Ok(result),
                result = tokio::time::timeout(deadline, work) => result,
            };
            if !matches!(result, Ok(Ok(()))) {
                let reason = if result.is_err() {
                    "deadline exceeded; outcome_unknown"
                } else {
                    "execution unavailable; outcome_unknown"
                };
                if let Ok(current) = owner.status(&log, &record.id).await {
                    let _ = storage::update(
                        &log,
                        &current,
                        S::Unavailable,
                        None,
                        Some(reason.into()),
                        None,
                    )
                    .await;
                }
            }
            if let Ok(current) = owner.status(&log, &record.id).await {
                owner.finish_progress(&current);
            }
            owner
                .0
                .active
                .lock()
                .await
                .remove(&(log.path().into(), record.id));
        });
    }
}
