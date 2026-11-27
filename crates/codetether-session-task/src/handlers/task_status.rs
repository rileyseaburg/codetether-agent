//! Verify outside the journal lock; conditionally commit against its revision.
use crate::{Host, params::Params};
use anyhow::{Result, anyhow};
use chrono::Utc;
use codetether_goal_core::{
    TaskEvent, TaskLog, TaskState,
    review::{LegacyCompletionFence, task_revision},
};
use codetether_tool_core::ToolResult;
pub async fn task_status<H: Host>(log: &TaskLog, mut p: Params) -> Result<ToolResult> {
    let id = p.id.clone().ok_or_else(|| anyhow!("`id` is required"))?;
    let status_str = p
        .status
        .clone()
        .ok_or_else(|| anyhow!("`status` is required"))?;
    let status = super::status_parse::parse_status(&status_str)?;
    let state = TaskState::from_log(&log.read_all().await?);
    let fence = match LegacyCompletionFence::capture(&state, &id, &status) {
        Ok(fence) => fence,
        Err(error) => return Ok(ToolResult::error(error.to_string())),
    };
    if let Some(refused) = super::task_review::check::<H>(log, &state, &id, &status, &mut p).await?
    {
        return Ok(refused);
    }
    let revision = task_revision(&state, &id);
    let event = TaskEvent::TaskStatus {
        at: Utc::now(),
        id,
        status,
        note: p.note,
    };
    if !super::task_snapshot::commit(log, event, revision, fence).await? {
        return Ok(ToolResult::error(
            "TASK_CHANGED_DURING_REVIEW: retry against the current task",
        ));
    }
    Ok(ToolResult::success(format!(
        "Task {} → {status_str}",
        p.id.unwrap_or_default()
    )))
}
