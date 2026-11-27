//! Record a verifier outcome only after the inherited execution gate allows it.
use crate::{Coordinator, Outcome, control, storage};
use codetether_goal_core::{
    TaskLog,
    review::{ReviewRecord, ReviewStatus as S},
};

impl Coordinator {
    pub(crate) async fn finalize(
        &self,
        log: &TaskLog,
        record: &ReviewRecord,
        result: Outcome,
        input: &str,
    ) -> anyhow::Result<()> {
        control::ready(&record.request.session_id).await?;
        let record = storage::update(
            log,
            record,
            S::Finalizing,
            None,
            Some(result.report),
            Some(result.identity),
        )
        .await?;
        self.stage(&record, codetether_review_progress::ReviewStage::Finalizing);
        control::ready(&record.request.session_id).await?;
        // A pause can outlive the earlier snapshot check; bind the final state again.
        if self.0.runner.snapshot(&record).await? != input {
            storage::update(
                log,
                &record,
                S::Stale,
                None,
                Some("review inputs changed before finalization".into()),
                None,
            )
            .await?;
            return Ok(());
        }
        storage::update(
            log,
            &record,
            if result.accepted {
                S::Passed
            } else {
                S::Failed
            },
            None,
            None,
            None,
        )
        .await?;
        Ok(())
    }
}
