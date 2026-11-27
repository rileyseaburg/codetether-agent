use chrono::Utc;
use codetether_goal_core::{AnswerReviewAction, AnswerReviewUpdate, TaskEvent, TaskState};
use std::cell::RefCell;

thread_local! { static STATE: RefCell<TaskState> = RefCell::default(); }
pub struct Journal;
impl Journal {
    pub fn reset() {
        STATE.with(|state| *state.borrow_mut() = super::state::active());
    }
}
impl codetether_goal_answer::Journal for Journal {
    fn read(_: &str) -> anyhow::Result<TaskState> {
        Ok(STATE.with(|state| state.borrow().clone()))
    }
    fn held(_: &str) -> bool {
        STATE.with(|state| state.borrow().answer_review.is_some())
    }
    async fn begin(id: &str, question: &str) -> anyhow::Result<bool> {
        Self::record(
            id,
            "g",
            question,
            AnswerReviewAction::Begin {
                question: question.into(),
            },
        )
        .await?;
        Ok(true)
    }
    async fn record(
        _: &str,
        goal: &str,
        review: &str,
        decision: AnswerReviewAction,
    ) -> anyhow::Result<()> {
        STATE.with(|state| {
            state
                .borrow_mut()
                .extend(&[TaskEvent::AnswerReview(AnswerReviewUpdate {
                    at: Utc::now(),
                    goal_id: goal.into(),
                    review_id: review.into(),
                    decision,
                })])
        });
        Ok(())
    }
}
