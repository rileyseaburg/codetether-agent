use super::support::*;
use codetether_goal_core::review::*;

#[test]
fn expired_or_unknown_outcomes_can_only_terminate_safely() {
    let (mut state, job) = running();
    assert!(update(&state, &job, 1, ReviewStatus::Running, 19).is_err());
    assert!(
        transition(
            &state,
            &job.id,
            1,
            ReviewStatus::Passed,
            None,
            Some("PASS".into()),
            None,
            1000
        )
        .is_err()
    );
    let unavailable = transition(
        &state,
        &job.id,
        1,
        ReviewStatus::Unavailable,
        None,
        Some("owner lost".into()),
        None,
        1000,
    )
    .unwrap();
    apply(&mut state, &unavailable);
    assert!(update(&state, &job, 2, ReviewStatus::Running, 1001).is_err());
}
