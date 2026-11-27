//! Opposition sees saved pending work and the observations behind the streak.
use super::{Args, Host, blocked_history};
use codetether_goal_core::{Goal, GoalStatus, TaskState};
use codetether_goal_verification::VerificationRequest;

pub(super) async fn build<H: Host>(
    session: &str,
    goal: &Goal,
    status: GoalStatus,
    state: &TaskState,
    args: &Args,
) -> anyhow::Result<VerificationRequest> {
    let mut request = VerificationRequest::from_goal(goal, status, &args.evidence);
    if status == GoalStatus::Blocked {
        super::pending_scope::append(&mut request, state);
        let records = H::read(session).await?;
        let observations: Vec<_> = records
            .iter()
            .rev()
            .filter(|r| r.goal_id == goal.id && r.claimed == blocked_history::KIND)
            .take(3)
            .map(|r| {
                format!(
                    "Runtime observation: {}\nWorker evidence: {}",
                    r.findings.as_deref().unwrap_or("missing"),
                    r.evidence.as_deref().unwrap_or("missing")
                )
            })
            .collect();
        request.evidence = format!(
            "Claimed external blocker: {}\nRecent observations (newest first; worker claims require independent rechecking):\n{}",
            args.blocker.as_deref().unwrap_or_default(),
            observations.join("\n\n")
        );
    }
    Ok(request)
}
