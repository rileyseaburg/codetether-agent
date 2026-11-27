//! Reuse the independent verifier without modifying the session goal.
use crate::VerifierFactory;
use codetether_goal_core::Task;
use codetether_goal_verification::Verdict;
use codetether_tool_core::ToolResult;
pub(super) async fn verify<F: VerifierFactory>(
    task: &Task,
    evidence: &str,
    model: Option<String>,
    workspace: Option<String>,
) -> anyhow::Result<ToolResult> {
    let workspace = workspace.map_or_else(std::env::current_dir, |p| Ok(p.into()))?;
    let verifier = F::create(model, workspace);
    let (verdict, identity, _) =
        codetether_goal_verification::review_task(&verifier, task, evidence).await;
    Ok(match verdict {
        Verdict::Pass => ToolResult::success(format!(
            "Task completion independently verified by {identity}"
        )),
        Verdict::Fail { findings } => {
            ToolResult::error(format!("TASK_VERIFICATION_FAILED: {findings}"))
        }
        Verdict::Unavailable { findings } => {
            ToolResult::error(format!("TASK_VERIFIER_UNAVAILABLE: {findings}"))
        }
    })
}

#[cfg(test)]
#[path = "task_review_tests.rs"]
mod tests;
