//! Preserve native control ownership and distinguish failure from unavailability.
use crate::{VerifierFactory, review_runner::ReviewRunner};
use anyhow::{Context, Result, ensure};
use codetether_goal_core::{Task, review::ReviewRecord};
use codetether_goal_verification::Verdict;
use codetether_review_coordinator::{Outcome, Runner};
use codetether_session_control::ControlHandle;

impl<F> ReviewRunner<F> {
    async fn ready(&self, job: &ReviewRecord) -> Result<()> {
        let control = ControlHandle::current().context("REVIEW_CONTROL_REQUIRED")?;
        ensure!(
            control.session_id() == Some(job.request.session_id.as_str())
                && control.same_execution(&self.control),
            "REVIEW_CONTROL_OWNER_MISMATCH"
        );
        control.wait_ready().await
    }
}

#[async_trait::async_trait]
impl<F: VerifierFactory + 'static> Runner for ReviewRunner<F> {
    async fn snapshot(&self, job: &ReviewRecord) -> Result<String> {
        self.ready(job).await?;
        Ok(self.inputs.capture(job).await?.digest.hex())
    }

    async fn verify(&self, task: &Task, job: &ReviewRecord) -> Result<Outcome> {
        self.ready(job).await?;
        ensure!(task.id == job.request.task_id, "REVIEW_TASK_MISMATCH");
        let inputs = self.inputs.execution(job).await?;
        let verifier = F::create(self.worker_model.clone(), inputs.workspace);
        let (verdict, identity, report) =
            codetether_goal_verification::review_task(&verifier, task, &job.request.evidence).await;
        self.ready(job).await?;
        let accepted = match verdict {
            Verdict::Pass => true,
            Verdict::Fail { .. } => false,
            Verdict::Unavailable { .. } => anyhow::bail!("TASK_VERIFIER_UNAVAILABLE"),
        };
        ensure!(
            !identity.trim().is_empty() && identity.len() <= 1024,
            "REVIEW_IDENTITY_REQUIRED"
        );
        Ok(Outcome {
            accepted,
            report,
            identity,
        })
    }
}
