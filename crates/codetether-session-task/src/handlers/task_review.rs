//! Fail closed before recording a task's claimed completion.
use crate::{Host, params::Params};
use codetether_goal_core::{SessionTaskStatus, TaskLog, TaskState};
use codetether_tool_core::ToolResult;
pub(super) async fn check<H: Host>(
    log: &TaskLog,
    state: &TaskState,
    id: &str,
    status: &SessionTaskStatus,
    params: &mut Params,
) -> anyhow::Result<Option<ToolResult>> {
    let Some(task) = state.tasks.get(id) else {
        return Ok(Some(ToolResult::error(
            "TASK_NOT_FOUND: add the task first",
        )));
    };
    if !matches!(status, SessionTaskStatus::Done) {
        return Ok(None);
    }
    let Some(evidence) = params
        .note
        .as_deref()
        .filter(|note| !note.trim().is_empty())
    else {
        return Ok(Some(ToolResult::error(
            "TASK_EVIDENCE_REQUIRED: provide evidence for the saved task; task remains open",
        )));
    };
    // Protected storage reviews completion atomically in the service, using
    // its own verifier and saved requirement. Do not run a second client review.
    if log.is_remote() {
        return Ok(None);
    }
    let result = H::verify_task(
        task,
        evidence,
        params.ct_current_model.clone(),
        params.ct_workspace.clone(),
    )
    .await?;
    if !result.success {
        return Ok(Some(result));
    }
    params.note = Some(format!("{}\nWorker evidence: {}", result.output, evidence));
    Ok(None)
}
