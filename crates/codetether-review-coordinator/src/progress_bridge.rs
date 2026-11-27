//! Bind verifier publications to this review, without trusting envelope identities.
use crate::{Coordinator, Outcome};
use codetether_goal_core::{Task, review::ReviewRecord};
use codetether_review_progress::Id;
use codetether_tool_progress::{MetadataSink, with_metadata};
use std::sync::Mutex;
impl Coordinator {
    pub(crate) async fn verify_with_progress(
        &self,
        task: &Task,
        record: &ReviewRecord,
    ) -> anyhow::Result<Outcome> {
        let hub = self.0.progress.clone();
        let id = Id::new(&record.id)?;
        let seen = Mutex::new(0_u64);
        let route = MetadataSink::new(move |value| {
            let Some((sequence, mut update)) = crate::progress_decode::decode(&value) else {
                return;
            };
            let Ok(mut seen) = seen.lock() else {
                return;
            };
            if sequence <= *seen {
                return;
            }
            *seen = sequence;
            let Some(current) = hub.latest(&id) else {
                return;
            };
            update.counts.tools_started = update
                .counts
                .tools_started
                .max(current.counts.tools_started);
            update.counts.tools_finished = update
                .counts
                .tools_finished
                .max(current.counts.tools_finished);
            update.counts.requirements_total = update
                .counts
                .requirements_total
                .max(current.counts.requirements_total);
            update.counts.requirements_finished = update
                .counts
                .requirements_finished
                .max(current.counts.requirements_finished);
            let _ = hub.publish(&id, update);
        });
        with_metadata(Some(route), self.0.runner.verify(task, record)).await
    }
}
