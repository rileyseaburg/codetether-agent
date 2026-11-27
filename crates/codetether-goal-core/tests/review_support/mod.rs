use codetether_goal_core::{TaskEvent, TaskState, review::*};

pub fn state() -> TaskState {
    TaskState::from_log(&[TaskEvent::TaskAdded {
        at: chrono::Utc::now(),
        id: "task".into(),
        content: "Verify behavior".into(),
        parent_id: None,
    }])
}
mod request;
pub use request::request;
mod update;
pub use update::{passed, update};
pub fn apply(state: &mut TaskState, record: &ReviewRecord) {
    state.extend(&[TaskEvent::TaskReview(ReviewEvent::new(record.clone()))]);
}
pub fn queued() -> (TaskState, ReviewRecord) {
    let mut state = state();
    let record = admit(&state, &request(), 10).unwrap();
    apply(&mut state, &record);
    (state, record)
}
pub fn running() -> (TaskState, ReviewRecord) {
    let (mut state, queued) = queued();
    let record = transition(
        &state,
        &queued.id,
        1,
        ReviewStatus::Running,
        Some("input".into()),
        None,
        Some("verifier".into()),
        20,
    )
    .unwrap();
    apply(&mut state, &record);
    (state, record)
}
