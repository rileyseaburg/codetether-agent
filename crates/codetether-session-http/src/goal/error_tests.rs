//! HTTP error mapping preserves authority boundaries and hides storage details.
use super::error::error;
use axum::http::StatusCode;
use codetether_goal_core::control::GoalControlError;

#[test]
fn delegated_goal_is_forbidden_without_exposing_owner_identifiers() {
    assert_eq!(
        error(GoalControlError::DelegatedGoal {
            goal_id: "private-goal".into(),
            parent_session_id: "private-parent".into(),
        }),
        (
            StatusCode::FORBIDDEN,
            "delegated goal edits require parent-session authority".into(),
        )
    );
}

#[test]
fn invalid_and_conflict_preserve_their_public_messages() {
    assert_eq!(
        error(GoalControlError::Invalid("invalid edit")),
        (StatusCode::BAD_REQUEST, "invalid edit".into())
    );
    assert_eq!(
        error(GoalControlError::Conflict("stale revision")),
        (StatusCode::CONFLICT, "stale revision".into())
    );
}

#[test]
fn storage_errors_do_not_expose_internal_details() {
    let failure = GoalControlError::Storage(anyhow::anyhow!("private/storage/path"));
    assert_eq!(
        error(failure),
        (
            StatusCode::INTERNAL_SERVER_ERROR,
            "native goal storage unavailable".into()
        )
    );
}
