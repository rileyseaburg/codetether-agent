//! Task admission for the `session_task` tool.
use crate::params::Params;
use anyhow::{Result, anyhow};
use chrono::Utc;
use codetether_goal_core::{TaskEvent, TaskLog};
use codetether_tool_core::ToolResult;
pub async fn task_add(log: &TaskLog, p: Params) -> Result<ToolResult> {
    let content = p.content.ok_or_else(|| anyhow!("`content` is required"))?;
    let id =
        p.id.unwrap_or_else(|| format!("t{}", Utc::now().timestamp_millis()));
    if codetether_goal_core::TaskState::from_log(&log.read_all().await?)
        .tasks
        .contains_key(&id)
    {
        return Ok(ToolResult::error(
            "TASK_ALREADY_EXISTS: preserve the saved requirement; cancel and add a distinct task for revised scope",
        ));
    }
    log.append(&TaskEvent::TaskAdded {
        at: Utc::now(),
        id: id.clone(),
        content: content.clone(),
        parent_id: p.parent_id,
    })
    .await?;
    Ok(ToolResult::success(format!("Added task {id}: {content}")))
}
