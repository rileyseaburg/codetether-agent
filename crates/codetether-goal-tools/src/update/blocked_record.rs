//! Encode durable blocker observations separately from verifier decisions.
use super::blocked_history::{self as history, Observation};
use codetether_goal_core::Goal;
use codetether_goal_verification::VerdictRecord;
pub(super) fn build(
    goal: &Goal,
    epoch: usize,
    blocker: &str,
    streak: u32,
    evidence: &str,
) -> anyhow::Result<VerdictRecord> {
    let observation = Observation {
        epoch,
        turn: goal.turns_used,
        blocker: blocker.into(),
        streak,
    };
    let mut record = VerdictRecord::new(
        &goal.id,
        history::KIND,
        false,
        "runtime-blocked-audit",
        &serde_json::to_string(&observation)?,
    );
    record.evidence = Some(evidence.into());
    record.goal_updated_at = Some(goal.last_updated_at);
    Ok(record)
}
