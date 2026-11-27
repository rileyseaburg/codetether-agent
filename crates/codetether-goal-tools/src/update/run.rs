//! Validate, audit and commit a requested terminal status.
use super::{Args, Host};
use crate::context;
use anyhow::Result;
use codetether_goal_core::GoalStatus;
use codetether_goal_verification::VerifierAgent;
use codetether_tool_core::ToolResult;
/// Construct the native verifier and request a checked transition.
/// # Arguments
/// * `args` - Requested status, evidence and injected context.
/// # Returns
/// Updated goal JSON or the existing validation/verifier refusal.
/// # Errors
/// Returns runtime, journal or transition errors.
/// # Examples
/// ```no_run
/// async fn run<H: codetether_goal_tools::UpdateHost>(args: codetether_goal_tools::UpdateArgs) -> anyhow::Result<()> {
///     let _result = codetether_goal_tools::update::<H>(args).await?;
///     Ok(())
/// }
/// ```
pub async fn run<H: Host>(args: Args) -> Result<ToolResult> {
    let verifier = H::verifier(&args);
    run_with::<H>(args, &verifier).await
}
/// Apply a transition only after the supplied independent verifier passes it.
/// # Arguments
/// * `args` - Requested status, evidence and injected context.
/// * `verifier` - Independent review implementation.
/// # Returns
/// Updated state or a model-visible refusal.
/// # Errors
/// Returns runtime, journal or transition errors.
/// # Examples
/// ```no_run
/// async fn check<H: codetether_goal_tools::UpdateHost>(args: codetether_goal_tools::UpdateArgs, verifier: &dyn codetether_goal_verification::VerifierAgent) -> anyhow::Result<()> {
///     let _result = codetether_goal_tools::update_with::<H>(args, verifier).await?;
///     Ok(())
/// }
/// ```

/// Apply a terminal goal transition only after `verifier` passes it.
pub async fn run_with<H: Host>(args: Args, verifier: &dyn VerifierAgent) -> Result<ToolResult> {
    let status = match args.status.as_str() {
        "complete" => GoalStatus::Complete,
        "blocked" => GoalStatus::Blocked,
        _ => return Ok(ToolResult::error("status must be complete or blocked")),
    };
    let session_id = context::session_id(args.session_id.clone())?;
    let (log, state) = H::current(&session_id).await?;
    let Some(goal) = state.goal.clone() else {
        return Ok(ToolResult::error("cannot update goal: no goal exists"));
    };
    if goal.status == GoalStatus::Paused {
        return Ok(ToolResult::error(
            "Goal is paused; resume it explicitly before requesting verification.",
        ));
    }
    if status == GoalStatus::Complete && state.has_pending_reviews() {
        return Ok(ToolResult::error(
            "GOAL_REVIEW_PENDING: required task reviews are still active; wait for their terminal state before requesting goal completion.",
        ));
    }
    if status == GoalStatus::Blocked {
        if let Some(refused) = super::blocked::check::<H>(&session_id, &goal, &log, &args).await? {
            return Ok(refused);
        }
    }
    let request = super::request::build::<H>(&session_id, &goal, status, &state, &args).await?;
    if let Some(refused) =
        codetether_goal_verification::audit::check::<H>(&session_id, &goal, &request, verifier)
            .await?
    {
        tracing::info!(session_id = %session_id, claimed = status.as_str(), "Goal transition not authorized");
        return Ok(refused);
    }
    super::commit::run::<H>(&session_id, &goal, status, &state).await
}
