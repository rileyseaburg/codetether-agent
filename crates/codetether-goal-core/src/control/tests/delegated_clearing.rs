//! Only accepted clear events release durable ownership.

use super::delegated_fixture as fixture;
use crate::{GoalEdited, TaskEvent, TaskState, control};

#[test]
fn delegated_goal_stale_clear_preserves_owner() {
    let state = fixture::state();
    let mut request = fixture::request(&state, "clear");
    request.goal_id = "stale".into();
    let mut events = vec![fixture::declaration(), fixture::assignment("goal")];
    events.push(TaskEvent::GoalEdited(GoalEdited {
        at: state.goal.unwrap().set_at,
        request,
    }));
    assert_eq!(TaskState::from_log(&events).goal_owner, state.goal_owner);
}

#[tokio::test]
async fn delegated_goal_user_clear_releases_owner_after_reload() {
    let (_directory, log) = fixture::log().await;
    let state = control::read(&log).await.unwrap();
    control::update_user(&log, fixture::request(&state, "clear"))
        .await
        .unwrap();
    let cleared = control::read(&log).await.unwrap();
    assert!(cleared.goal.is_none());
    assert!(cleared.goal_owner.is_none());
}

#[test]
fn delegated_goal_native_clear_releases_owner() {
    let now = fixture::state().goal.unwrap().set_at;
    let events = [
        fixture::declaration(),
        fixture::assignment("goal"),
        TaskEvent::GoalCleared {
            at: now,
            reason: "Parent withdrawal".into(),
        },
    ];
    let cleared = TaskState::from_log(&events);
    assert!(cleared.goal.is_none());
    assert!(cleared.goal_owner.is_none());
}
