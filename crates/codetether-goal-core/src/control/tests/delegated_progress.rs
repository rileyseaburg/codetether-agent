//! Task progress and verifier-checked lifecycle status do not transfer goal ownership.

use super::delegated_fixture as fixture;
use crate::{GoalStatus, GoalStatusChecked, SessionTaskStatus, TaskEvent, TaskState};
use serde_json::json;

#[test]
fn delegated_goal_allows_tasks_progress_and_checked_status() {
    let now = fixture::state().goal.unwrap().set_at;
    let mut events = vec![fixture::declaration(), fixture::assignment("goal")];
    events.push(TaskEvent::TaskAdded {
        at: now,
        id: "todo".into(),
        content: "Test ownership".into(),
        parent_id: None,
    });
    events.push(TaskEvent::TaskStatus {
        at: now,
        id: "todo".into(),
        status: SessionTaskStatus::Done,
        note: Some("Tests run".into()),
    });
    events.push(
        serde_json::from_value(json!({
            "kind": "goal_reaffirmed", "at": now, "progress_note": "Progress reported"
        }))
        .unwrap(),
    );
    events.push(super::fixture::events().remove(1));
    events.push(TaskEvent::GoalStatusChecked(GoalStatusChecked {
        at: now,
        goal_id: "goal".into(),
        expected_updated_at: now,
        status: GoalStatus::Complete,
    }));
    let state = TaskState::from_log(&events);
    assert_eq!(state.goal_owner, fixture::state().goal_owner);
    assert_eq!(state.tasks["todo"].status, SessionTaskStatus::Done);
    assert_eq!(state.goal.as_ref().unwrap().status, GoalStatus::Complete);
    assert_eq!(state.goal.unwrap().tokens_used, 37);
}
