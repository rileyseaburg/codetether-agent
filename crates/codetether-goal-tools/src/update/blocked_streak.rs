//! Count consecutive runtime turns without treating retries as new observations.
use super::blocked_history::Observation;
use codetether_goal_verification::VerdictRecord;

pub(super) fn next(
    previous: Option<(&VerdictRecord, Observation)>,
    epoch: usize,
    turn: u32,
    blocker: &str,
    evidence: &str,
) -> Result<u32, &'static str> {
    let Some((record, previous)) = previous.filter(|(_, previous)| previous.epoch == epoch) else {
        return Ok(1);
    };
    if previous.turn >= turn {
        return Err("Already reported a blocker this goal turn; repeated calls do not count.");
    }
    if previous.blocker != blocker || previous.turn.checked_add(1) != Some(turn) {
        return Ok(1);
    }
    if record.evidence.as_deref().map(str::trim) == Some(evidence.trim()) {
        return Err("Repeated evidence does not establish another observed blocker turn.");
    }
    Ok(previous.streak.saturating_add(1))
}

#[cfg(test)]
#[path = "blocked_streak_tests.rs"]
mod tests;
