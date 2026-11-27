//! Historical verdicts and current task completion are separate facts.
use codetether_goal_core::{
    TaskLog, TaskState,
    review::{ReviewRecord, project},
};
use codetether_tool_core::ToolResult;
pub(crate) async fn result(
    log: &TaskLog,
    record: &ReviewRecord,
    owner: &codetether_review_coordinator::Coordinator,
) -> anyhow::Result<ToolResult> {
    let state = TaskState::from_log(&log.read_all().await?);
    let current = state
        .reviews
        .get(&record.id)
        .ok_or_else(|| anyhow::anyhow!("REVIEW_NOT_FOUND"))?;
    let mut result = project(&state, current)?;
    if let Some((progress, timings)) = owner.observe(current) {
        result.observation.progress = Some(progress);
        result.observation.timings = Some(timings);
    }
    Ok(ToolResult::success(serde_json::to_string(&result)?))
}
