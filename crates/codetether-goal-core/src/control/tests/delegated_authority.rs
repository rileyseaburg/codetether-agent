//! Model edits are rejected without appending; authenticated human edits remain available.

use super::delegated_fixture as fixture;
use crate::control::{GoalControlError, read, update, update_user};

#[tokio::test]
async fn delegated_goal_rejects_every_model_edit_with_typed_error() {
    let (_directory, log) = fixture::log().await;
    let original = tokio::fs::read(log.path()).await.unwrap();
    let state = read(&log).await.unwrap();
    for action in [
        "edit",
        "pause",
        "resume",
        "execute",
        "clear",
        "override",
        "force_complete",
    ] {
        let mut edit = fixture::request(&state, action);
        edit.objective = Some("Attempted rewrite".into());
        edit.success_criteria = Some(vec!["Attempted criterion".into()]);
        edit.forbidden = Some(vec!["Attempted constraint".into()]);
        edit.token_budget = Some(Some(200));
        assert!(matches!(update(&log, edit).await,
            Err(GoalControlError::DelegatedGoal { goal_id, parent_session_id })
            if goal_id == "goal" && parent_session_id == "parent-session"));
    }
    assert_eq!(tokio::fs::read(log.path()).await.unwrap(), original);
}

#[tokio::test]
async fn delegated_goal_allows_explicit_human_controls() {
    for action in [
        "edit",
        "pause",
        "resume",
        "execute",
        "clear",
        "override",
        "force_complete",
    ] {
        let (_directory, log) = fixture::log().await;
        let before = read(&log).await.unwrap();
        let after = update_user(&log, fixture::request(&before, action))
            .await
            .unwrap();
        assert_eq!(after.goal_owner.is_none(), action == "clear");
        assert_eq!(log.read_all().await.unwrap().len(), 3);
    }
}
