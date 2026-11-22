//! Legacy goal events and snapshots keep their wire representation.

use super::delegated_fixture as fixture;
use crate::{GoalAssignment, TaskEvent, TaskState};
use serde_json::json;

#[test]
fn delegated_assignment_has_separate_wire_event() {
    let event = fixture::assignment("goal");
    let encoded = serde_json::to_value(&event).unwrap();
    assert_eq!(
        encoded,
        json!({"kind": "goal_assigned", "at": "2026-01-01T00:00:00Z",
        "goal_id": "goal", "parent_session_id": "parent-session"})
    );
    let TaskEvent::GoalAssigned(owner) = serde_json::from_value(encoded).unwrap() else {
        panic!("assignment expected")
    };
    assert_eq!(owner, fixture::state().goal_owner.unwrap());
    let declaration = serde_json::to_value(fixture::declaration()).unwrap();
    assert!(declaration.get("goal_owner").is_none());
    assert!(declaration.get("parent_session_id").is_none());
    let restored: TaskEvent = serde_json::from_value(declaration.clone()).unwrap();
    assert_eq!(serde_json::to_value(restored).unwrap(), declaration);
}

#[test]
fn legacy_task_state_defaults_to_no_goal_owner() {
    let ordinary = TaskState::from_log(&[fixture::declaration()]);
    let snapshot = serde_json::to_value(&ordinary).unwrap();
    assert!(snapshot.get("goal_owner").is_none());
    let restored: TaskState = serde_json::from_value(snapshot.clone()).unwrap();
    assert!(restored.goal_owner.is_none());
    assert_eq!(serde_json::to_value(restored).unwrap(), snapshot);
    let mut explicit_null = snapshot;
    explicit_null["goal_owner"] = json!(null);
    assert!(
        serde_json::from_value::<TaskState>(explicit_null)
            .unwrap()
            .goal_owner
            .is_none()
    );
    assert!(
        serde_json::from_value::<Option<GoalAssignment>>(json!(null))
            .unwrap()
            .is_none()
    );
}
