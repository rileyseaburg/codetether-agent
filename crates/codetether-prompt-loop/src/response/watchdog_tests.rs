//! Shared recovery budget regressions.
use super::*;

#[test]
fn repeated_success_or_failure_cannot_restart_the_budget() {
    let mut state = LoopState::new(None);
    let mut before = StepEvidence::default();
    for i in 1..=MAX_STEPS_WITHOUT_PROGRESS {
        let mut after = before;
        after.successes += u64::from(i % 2);
        let result = state.record_step(before, after, 0);
        if i == MAX_STEPS_WITHOUT_PROGRESS {
            assert_eq!(result.unwrap_err().steps, i);
        } else {
            result.unwrap();
        }
        before = after;
    }
}

#[test]
fn waiting_pauses_and_new_observations_reset_the_streak() {
    let mut state = LoopState::new(None);
    let mut before = StepEvidence::default();
    state.record_step(before, before, 0).unwrap();
    for _ in 0..20 {
        let mut after = before;
        after.waits += 1;
        state.record_step(before, after, 0).unwrap();
        before = after;
    }
    assert_eq!(state.stagnant_steps, 1);
    for _ in 0..20 {
        let mut after = before;
        after.discoveries += 1;
        state.record_step(before, after, 0).unwrap();
        before = after;
    }
    assert_eq!(state.stagnant_steps, 0);
}
