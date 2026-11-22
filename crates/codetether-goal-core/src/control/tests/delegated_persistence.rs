//! Parent ownership survives journal and snapshot reloads without changing goal data.

use super::delegated_fixture as fixture;
use crate::{TaskLog, TaskState, control, goal_block, governance_block};

#[tokio::test]
async fn delegated_goal_ownership_is_durable_and_rendered() {
    let (_directory, log) = fixture::log().await;
    let reopened = TaskLog::at(log.path().to_path_buf());
    let state = control::read(&reopened).await.unwrap();
    assert_eq!(state.goal_owner, fixture::state().goal_owner);
    let before = TaskState::from_log(&[fixture::declaration()]);
    assert_eq!(
        serde_json::to_value(&state.goal).unwrap(),
        serde_json::to_value(&before.goal).unwrap()
    );
    let snapshot = serde_json::to_vec(&state).unwrap();
    let restored: TaskState = serde_json::from_slice(&snapshot).unwrap();
    assert_eq!(restored.goal_owner, state.goal_owner);
    for block in [goal_block(&restored), governance_block(&restored)] {
        let block = block.unwrap();
        assert!(block.contains("parent session parent-session owns this goal"));
        assert!(block.contains("only add TODOs and report task progress"));
        assert!(block.contains("independent verifier-gated status updates"));
    }
}

#[test]
fn delegated_goal_assignment_ignores_missing_or_stale_goal() {
    assert!(
        TaskState::from_log(&[fixture::assignment("goal")])
            .goal_owner
            .is_none()
    );
    let events = [
        fixture::declaration(),
        fixture::assignment("goal"),
        fixture::assignment("stale"),
    ];
    assert_eq!(
        TaskState::from_log(&events).goal_owner,
        fixture::state().goal_owner
    );
}
