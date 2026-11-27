use super::support::*;
use codetether_goal_core::{SessionTaskStatus, review::*};

#[test]
fn passed_event_completes_atomically_and_duplicate_replay_is_idempotent() {
    let (mut state, job) = running();
    let passed = passed(&state, &job);
    assert_ne!(state.tasks["task"].status, SessionTaskStatus::Done);
    apply(&mut state, &passed);
    assert_eq!(state.tasks["task"].status, SessionTaskStatus::Done);
    assert_eq!(state.reviews[&job.id].status, ReviewStatus::Passed);
    assert_eq!(task_revision(&state, "task"), 2);
    apply(&mut state, &passed);
    assert_eq!(task_revision(&state, "task"), 2);
    assert_eq!(admit(&state, &request(), 2000).unwrap(), passed);
}
