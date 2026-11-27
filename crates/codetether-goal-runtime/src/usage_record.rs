//! Serialize charge and retry identity in one durable journal append.
use super::JournalUsageRecorder;
use anyhow::Context;
use codetether_goal_core::{TaskEvent, TaskState, usage::UsageObservation};
use codetether_session_control::{GateFuture, usage::Recorder};

impl Recorder for JournalUsageRecorder {
    fn record<'a>(&'a self, execution: &'a str, sequence: u64, tokens: usize) -> GateFuture<'a> {
        Box::pin(async move {
            let tokens = i64::try_from(tokens).context("USAGE_TOKEN_OVERFLOW")?;
            let charge = UsageObservation::new(
                self.goal_id.clone(),
                execution.to_owned(),
                sequence,
                tokens,
            )?;
            let log = self.log.clone();
            tokio::task::spawn_blocking(move || {
                log.transaction_blocking(|events| {
                    let state = TaskState::from_log(events);
                    let event = if state.check_usage(&charge)? {
                        Some(TaskEvent::GoalUsage(charge))
                    } else {
                        // A prior append may have reached the page cache but
                        // returned a sync error. Reassert durability before ACK.
                        std::fs::OpenOptions::new()
                            .write(true)
                            .open(log.path())?
                            .sync_data()
                            .context("USAGE_RETRY_SYNC_FAILED")?;
                        None
                    };
                    Ok(((), event))
                })
            })
            .await
            .context("USAGE_RECORD_WORKER_FAILED")?
        })
    }
}
