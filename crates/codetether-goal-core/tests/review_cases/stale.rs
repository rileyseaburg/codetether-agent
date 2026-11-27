use super::support::*;
use codetether_goal_core::{SessionTaskStatus, TaskEvent, review::*};

#[test]
fn stale_task_revision_or_lease_cannot_complete() {
    let (mut state, job) = running();
    assert!(
        transition(
            &state,
            &job.id,
            2,
            ReviewStatus::Passed,
            None,
            Some("PASS".into()),
            None,
            30
        )
        .is_err()
    );
    let old = passed(&state, &job);
    state.extend(&[TaskEvent::TaskStatus {
        at: chrono::Utc::now(),
        id: "task".into(),
        status: SessionTaskStatus::InProgress,
        note: None,
    }]);
    assert_eq!(task_revision(&state, "task"), 2);
    apply(&mut state, &old);
    assert_eq!(state.tasks["task"].status, SessionTaskStatus::InProgress);
    assert_eq!(state.reviews[&job.id], job);
}
