use super::support::*;
use codetether_goal_core::{SessionTaskStatus, review::*};

#[test]
fn running_updates_bind_inputs_and_finalizing_can_pass() {
    let (mut state, queued) = queued();
    let first = update(&state, &queued, 1, ReviewStatus::Running, 20).unwrap();
    apply(&mut state, &first);
    let bound = transition(
        &state,
        &queued.id,
        1,
        ReviewStatus::Running,
        Some("input".into()),
        None,
        None,
        21,
    )
    .unwrap();
    apply(&mut state, &bound);
    let finalizing = transition(
        &state,
        &queued.id,
        1,
        ReviewStatus::Finalizing,
        None,
        Some("PASS".into()),
        Some("verifier".into()),
        22,
    )
    .unwrap();
    apply(&mut state, &finalizing);
    let complete = update(&state, &queued, 1, ReviewStatus::Passed, 23).unwrap();
    apply(&mut state, &complete);
    assert_eq!(state.tasks["task"].status, SessionTaskStatus::Done);
}
