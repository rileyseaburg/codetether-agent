use super::support::*;
use codetether_goal_core::review::*;

#[test]
fn recovery_and_heartbeat_keep_lease_fences() {
    let (mut state, old) = running();
    let beat = update(&state, &old, 1, ReviewStatus::Running, 21).unwrap();
    apply(&mut state, &beat);
    assert_eq!(state.reviews[&old.id].updated_at_ms, 21);
    let queued = update(&state, &old, 1, ReviewStatus::Queued, 22).unwrap();
    apply(&mut state, &queued);
    assert!(queued.input_digest.is_none());
    let next = update(&state, &old, 2, ReviewStatus::Running, 23).unwrap();
    apply(&mut state, &next);
    assert_eq!(next.attempt, 2);
    assert!(update(&state, &old, 1, ReviewStatus::Running, 24).is_err());
}
