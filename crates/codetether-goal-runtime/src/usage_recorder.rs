//! Local, owner-bound implementation of durable review usage accounting.
use anyhow::{Context, Result, ensure};
use codetether_goal_core::{TaskLog, TaskState};

#[path = "usage_record.rs"]
mod record;

/// Records incurred usage against an original goal, even after it is replaced.
///
/// This capability is only for an authoritative local journal. A protected
/// service must supply its own service-owned log; clients cannot bypass routing.
/// Binding grants neither execution permission nor an increased budget.
/// # Examples
/// Bind with `JournalUsageRecorder::bind(log, original_goal_id).await?`, then
/// explicitly install the returned recorder using session-control's usage scope
/// alongside the already authenticated parent control.
pub struct JournalUsageRecorder {
    log: TaskLog,
    goal_id: String,
}

impl JournalUsageRecorder {
    /// Retain and confirm the original authoritative journal/goal binding.
    /// # Arguments
    /// `log` must already be owner-selected local authority; `goal_id` identifies
    /// an accepted goal in that journal, not necessarily its current goal.
    /// # Returns
    /// A recorder; it is not installed globally or attached to any execution.
    /// # Errors
    /// Rejects remote routing, malformed identity, absent goal, invalid history,
    /// unavailable files and blocking-worker failures. There is no local fallback.
    /// # Examples
    /// See [`JournalUsageRecorder`] for explicit installation.
    pub async fn bind(log: TaskLog, goal_id: String) -> Result<Self> {
        ensure!(!log.is_remote(), "USAGE_OWNER_REQUIRES_LOCAL_AUTHORITY");
        ensure!(
            !goal_id.trim().is_empty() && goal_id.len() <= 4096,
            "USAGE_ID_INVALID"
        );
        tokio::task::spawn_blocking(move || {
            let path = std::fs::canonicalize(log.path()).context("USAGE_JOURNAL_UNAVAILABLE")?;
            let log = TaskLog::local(path);
            TaskState::from_log(&log.read_all_blocking()?).ensure_usage_goal(&goal_id)?;
            Ok(Self { log, goal_id })
        })
        .await
        .context("USAGE_BIND_WORKER_FAILED")?
    }
}
