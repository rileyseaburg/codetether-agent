//! Task identity and status validation using service-owned history.
use crate::Reviewer;
use anyhow::{Result, ensure};
use codetether_goal_core::{SessionTaskStatus, TaskState};

pub(super) fn add(
    state: &TaskState,
    id: &str,
    content: &str,
    parent: &Option<String>,
) -> Result<()> {
    ensure!(
        !id.trim().is_empty() && !content.trim().is_empty(),
        "empty task requirement"
    );
    ensure!(
        !state.tasks.contains_key(id),
        "TASK_ALREADY_EXISTS: saved requirements are immutable"
    );
    if let Some(parent) = parent {
        ensure!(
            state.tasks.contains_key(parent),
            "parent task does not exist"
        );
    }
    Ok(())
}

pub(super) fn status(
    state: &TaskState,
    id: &str,
    status: &SessionTaskStatus,
    note: &mut Option<String>,
    reviewer: &impl Reviewer,
) -> Result<()> {
    let task = state
        .tasks
        .get(id)
        .ok_or_else(|| anyhow::anyhow!("TASK_NOT_FOUND"))?;
    if *status == SessionTaskStatus::Done {
        let evidence = note
            .as_deref()
            .filter(|value| !value.trim().is_empty())
            .ok_or_else(|| anyhow::anyhow!("TASK_EVIDENCE_REQUIRED"))?;
        let decision = reviewer.verify(task, evidence)?;
        *note = Some(format!(
            "Service verification: {decision}\nWorker evidence: {evidence}"
        ));
    }
    Ok(())
}
