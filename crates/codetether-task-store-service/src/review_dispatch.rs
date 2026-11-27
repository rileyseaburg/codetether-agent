//! Authenticated review operations; transport completion is not task completion.
use crate::ReviewOwner;
use anyhow::{Context, Result, bail, ensure};
use codetether_goal_core::{TaskLog, TaskState, review::project};
use codetether_task_store_client::{Operation, Response};

impl ReviewOwner {
    pub(super) fn handle(
        &self,
        uid: u32,
        key: &str,
        log: &TaskLog,
        operation: Operation,
    ) -> Result<Response> {
        ensure!(
            tokio::runtime::Handle::try_current().is_err(),
            "review dispatch requires a blocking service worker"
        );
        self.runtime
            .as_ref()
            .context("review owner is shutting down")?
            .block_on(self.execute(uid, key, log, operation))
    }

    async fn execute(
        &self,
        uid: u32,
        key: &str,
        log: &TaskLog,
        operation: Operation,
    ) -> Result<Response> {
        let id = match operation {
            submit @ Operation::ReviewSubmit { .. } => {
                crate::review_submit::submit(self, log, uid, key, submit).await?
            }
            Operation::ReviewStatus { review_id, .. } => review_id,
            Operation::ReviewCancel { review_id, .. } => {
                // The authenticated UID/key already selected this private journal.
                self.coordinator.cancel(log, &review_id).await?;
                review_id
            }
            Operation::Read | Operation::Append { .. } | Operation::Capabilities { .. } => {
                bail!("REVIEW_OPERATION_REQUIRED")
            }
        };
        // Use one fresh journal projection so a concurrent reopen cannot be
        // mistaken for current completion by reusing a historical PASS receipt.
        let state = TaskState::from_log(&log.read_all().await?);
        ensure!(state.review_errors.is_empty(), "REVIEW_INVALID_JOURNAL");
        let record = state.reviews.get(&id).context("REVIEW_NOT_FOUND")?;
        let mut result = project(&state, record)?;
        if let Some((progress, timings)) = self.coordinator.observe(record) {
            result.observation.progress = Some(progress);
            result.observation.timings = Some(timings);
        }
        Ok(Response {
            review_result: Some(result),
            ..Response::default()
        })
    }
}
