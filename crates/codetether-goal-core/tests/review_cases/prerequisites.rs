use super::support::*;
use codetether_goal_core::review::*;

#[test]
fn queued_and_unbound_reviews_cannot_pass() {
    let (mut state, job) = queued();
    assert!(
        transition(
            &state,
            &job.id,
            0,
            ReviewStatus::Passed,
            Some("input".into()),
            Some("PASS".into()),
            Some("verifier".into()),
            20
        )
        .is_err()
    );
    let running = update(&state, &job, 1, ReviewStatus::Running, 20).unwrap();
    apply(&mut state, &running);
    assert!(
        transition(
            &state,
            &job.id,
            1,
            ReviewStatus::Passed,
            Some("input".into()),
            Some("PASS".into()),
            Some("verifier".into()),
            21
        )
        .is_err()
    );
    assert!(
        transition(
            &state,
            &job.id,
            1,
            ReviewStatus::Finalizing,
            Some("input".into()),
            Some(" ".into()),
            Some("verifier".into()),
            21
        )
        .is_err()
    );
}
