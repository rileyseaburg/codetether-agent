//! Commit only the goal revision inspected by the independent verifier.
use super::Host;
use anyhow::Result;
use codetether_goal_core::{Goal, GoalStatus};
use codetether_tool_core::ToolResult;

pub(super) async fn run<H: Host>(
    session: &str,
    goal: &Goal,
    status: GoalStatus,
    inspected: &codetether_goal_core::TaskState,
) -> Result<ToolResult> {
    let (_, current) = H::current(session).await?;
    if status == GoalStatus::Complete && current.has_pending_reviews() {
        return Ok(ToolResult::error(
            "GOAL_REVIEW_PENDING: a required task review is still active; the goal verifier result was not applied.",
        ));
    }
    if status == GoalStatus::Blocked {
        if serde_json::to_value(&current.tasks)? != serde_json::to_value(&inspected.tasks)? {
            return Ok(ToolResult::error(
                "GOAL_VERIFICATION_STALE: task scope changed during blocked review; continue with the current requirements.",
            ));
        }
    }
    if !H::set_status_if_current(session, goal, status).await? {
        return Ok(ToolResult::error(
            "GOAL_VERIFICATION_STALE: the goal changed, was held, or has pending task reviews. \
             The verifier result was not applied; inspect the current goal before retrying.",
        ));
    }
    let (_, state) = H::current(session).await?;
    Ok(crate::response::result(&state))
}
