//! Confined independent execution using service-selected snapshot authority.
use crate::review::CommandReviewer;
use anyhow::{Result, ensure};
use codetether_goal_core::{Task, review::ReviewRecord};
use codetether_review_coordinator::{BoundInputs, Outcome, Runner};

pub(super) struct CommandRunner {
    pub inputs: BoundInputs,
    pub reviewer: CommandReviewer,
}

#[async_trait::async_trait]
impl Runner for CommandRunner {
    async fn snapshot(&self, job: &ReviewRecord) -> Result<String> {
        Ok(self.inputs.capture(job).await?.digest.hex())
    }

    async fn verify(&self, task: &Task, job: &ReviewRecord) -> Result<Outcome> {
        ensure!(task.id == job.request.task_id, "REVIEW_TASK_MISMATCH");
        ensure!(job.lease_generation > 0, "REVIEW_EXECUTION_LEASE_REQUIRED");
        let inputs = self.inputs.execution(job).await?;
        let execution = format!("{}:{}", job.id, job.lease_generation);
        // Mount captured bytes at the original workspace path so absolute
        // references in saved requirements cannot accidentally inspect live edits.
        self.reviewer
            .verify_snapshot(task, &job.request.evidence, &inputs.workspace, &execution)
            .await
    }
}
