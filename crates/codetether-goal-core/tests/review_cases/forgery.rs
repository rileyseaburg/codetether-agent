use super::support::*;
use codetether_goal_core::{SessionTaskStatus, TaskEvent, review::*};

#[test]
fn forged_initial_pass_and_programmatic_unknown_schema_have_no_effect() {
    let (mut state, job) = running();
    let passing = passed(&state, &job);
    state.extend(&[TaskEvent::TaskReview(ReviewEvent {
        schema_version: 999,
        record: passing.clone(),
    })]);
    assert_eq!(state.reviews[&job.id], job);
    let mut fresh = super::support::state();
    apply(&mut fresh, &passing);
    assert!(fresh.reviews.is_empty());
    assert_eq!(fresh.tasks["task"].status, SessionTaskStatus::Pending);
}
