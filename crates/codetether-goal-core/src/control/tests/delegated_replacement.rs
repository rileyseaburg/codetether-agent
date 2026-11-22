//! Accepted replacement releases ownership; rejected declarations retain it.

use super::delegated_fixture as fixture;
use crate::{AnswerReviewAction, AnswerReviewUpdate, GoalSourceKind, TaskEvent, TaskState};

#[test]
fn delegated_goal_replacement_releases_owner() {
    let mut replacement = fixture::declaration();
    if let TaskEvent::GoalSet { goal_id, .. } = &mut replacement {
        *goal_id = "new-goal".into();
    }
    let events = [
        fixture::declaration(),
        fixture::assignment("goal"),
        replacement,
        fixture::assignment("goal"),
    ];
    let state = TaskState::from_log(&events);
    assert_eq!(state.goal.unwrap().id, "new-goal");
    assert!(state.goal_owner.is_none());
}

#[test]
fn delegated_goal_rejected_replacement_retains_owner() {
    let review = TaskEvent::AnswerReview(AnswerReviewUpdate {
        at: fixture::state().goal.unwrap().set_at,
        goal_id: "goal".into(),
        review_id: "review".into(),
        decision: AnswerReviewAction::Begin {
            question: "Why?".into(),
        },
    });
    let mut events = vec![
        fixture::declaration(),
        fixture::assignment("goal"),
        review,
        fixture::declaration(),
    ];
    assert_eq!(
        TaskState::from_log(&events).goal_owner,
        fixture::state().goal_owner
    );
    let mut replacement = fixture::declaration();
    if let TaskEvent::GoalSet { source_kind, .. } = &mut replacement {
        *source_kind = GoalSourceKind::UserProvided;
    }
    events.push(replacement);
    let state = TaskState::from_log(&events);
    assert!(state.goal_owner.is_none());
    assert!(state.answer_review.is_none());
}
