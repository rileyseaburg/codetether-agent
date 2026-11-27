//! Require a durable three-turn blocker audit before invoking opposition.
use super::{Args, Host, blocked_history as history};
use codetether_goal_core::{Goal, TaskLog};
use codetether_tool_core::ToolResult;

pub(super) async fn check<H: Host>(
    session: &str,
    goal: &Goal,
    log: &TaskLog,
    args: &Args,
) -> anyhow::Result<Option<ToolResult>> {
    if let Some(refusal) = super::blocked_kind::refusal(args.blocker_kind.as_deref()) {
        return Ok(Some(refusal));
    }
    use super::blocked_kind::audit_required as refuse;
    let Some(blocker) = args
        .blocker
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty() && s.len() <= 2000)
    else {
        return Ok(refuse("Supply a stable external blocker description."));
    };
    if !goal.status.is_active() || args.evidence.trim().is_empty() {
        return Ok(Some(ToolResult::error(
            "Blocked review requires an active goal and concrete observed evidence.",
        )));
    }
    let epoch = history::epoch(&log.read_all().await?);
    let records = H::read(session).await?;
    let streak = match super::blocked_streak::next(
        history::last(&records, &goal.id),
        epoch,
        goal.turns_used,
        blocker,
        &args.evidence,
    ) {
        Ok(streak) => streak,
        Err(reason) => return Ok(refuse(reason)),
    };
    let record = super::blocked_record::build(goal, epoch, blocker, streak, &args.evidence)?;
    H::append(session, &record).await?;
    Ok(if streak < 3 {
        refuse(
            "The same blocker must persist across three consecutive goal turns with fresh evidence; no stopping decision has been authorized.",
        )
    } else {
        None
    })
}
