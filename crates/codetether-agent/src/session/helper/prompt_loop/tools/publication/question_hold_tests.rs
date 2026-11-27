//! A question-dialog clarification must hold execution beyond answer delivery.
use super::*;
#[tokio::test]
async fn question_explanation_holds_execution_until_human_continues() {
    let session = crate::session::tasks::answer_review_test_support::session().await;
    let reply = Reply { questions: "May I run Terraform?".into(), answers:
            "it wasnt lost i asked you to explain why you need tthat srcipt and wha thcange sit is mamking".into() };
    hold_question(&session, &reply).await.unwrap();
    assert!(answer_review::held(&session.id));
    assert!(
        crate::session::runtime::boundary::ensure_running(&session.id)
            .await
            .is_err()
    );
    let review = answer_review::read(&session.id)
        .unwrap()
        .answer_review
        .unwrap();
    let question = review.question.unwrap();
    assert!(question.contains(&reply.questions));
    assert!(question.contains(&reply.answers));
    use crate::session::tasks::AnswerReviewAction;
    answer_review::record(
        &session.id,
        &review.goal_id,
        &review.id,
        AnswerReviewAction::Answered,
    )
    .await
    .unwrap();
    assert!(answer_review::held(&session.id));
    assert!(answer_review::ready(&session.id));
    answer_review::record(
        &session.id,
        &review.goal_id,
        &review.id,
        AnswerReviewAction::ResumeRequested,
    )
    .await
    .unwrap();
    assert!(!answer_review::held(&session.id));
}
