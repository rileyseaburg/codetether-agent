//! Claim and run one independent review, then fence its final verdict.
use crate::{Coordinator, control, storage};
use anyhow::Result;
use codetether_goal_core::{
    TaskLog,
    review::{ReviewRecord, ReviewStatus as S},
};
impl Coordinator {
    pub(crate) async fn execute(&self, log: &TaskLog, queued: &ReviewRecord) -> Result<()> {
        control::ready(&queued.request.session_id).await?;
        let (record, task) = crate::claim::claim(log, queued).await?;
        self.stage(&record, codetether_review_progress::ReviewStage::Snapshot);
        let input = self.0.runner.snapshot(&record).await?;
        let record =
            storage::update(log, &record, S::Running, Some(input.clone()), None, None).await?;
        self.stage(
            &record,
            codetether_review_progress::ReviewStage::ProviderResolution,
        );
        control::ready(&record.request.session_id).await?;
        let result = self.verify_with_progress(&task, &record).await?;
        control::ready(&record.request.session_id).await?;
        if self.0.runner.snapshot(&record).await? != input {
            storage::update(
                log,
                &record,
                S::Stale,
                None,
                Some("review inputs changed".into()),
                None,
            )
            .await?;
            return Ok(());
        }
        self.finalize(log, &record, result, &input).await
    }
}
