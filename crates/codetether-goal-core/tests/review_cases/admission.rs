use super::support::*;
use codetether_goal_core::{SessionTaskStatus, review::*};

#[test]
fn admission_is_durable_pending_and_idempotent_even_after_deadline() {
    let (state, job) = queued();
    assert_eq!(state.tasks["task"].status, SessionTaskStatus::Pending);
    assert_eq!(state.reviews[&job.id], job);
    assert_eq!(admit(&state, &request(), 2000).unwrap(), job);
    assert_eq!(
        admit(&super::support::state(), &request(), 10).unwrap(),
        job
    );
}

#[test]
fn request_conflicts_and_active_other_requests_are_refused() {
    let (state, _) = queued();
    let mut changed = request();
    changed.evidence = "different".into();
    assert!(
        admit(&state, &changed, 20)
            .unwrap_err()
            .to_string()
            .contains("IDEMPOTENCY_CONFLICT")
    );
    changed.request_id = "other".into();
    assert!(
        admit(&state, &changed, 20)
            .unwrap_err()
            .to_string()
            .contains("ALREADY_ACTIVE")
    );
}

#[test]
fn admission_rejects_missing_task_stale_revision_empty_input_and_deadline() {
    let state = state();
    assert!(admit(&state, &request(), 1000).is_err());
    let mut bad = request();
    bad.expected_revision = 0;
    assert!(admit(&state, &bad, 10).is_err());
    bad = request();
    bad.task_id = "missing".into();
    assert!(admit(&state, &bad, 10).is_err());
    bad = request();
    bad.evidence = " ".into();
    assert!(admit(&state, &bad, 10).is_err());
}
