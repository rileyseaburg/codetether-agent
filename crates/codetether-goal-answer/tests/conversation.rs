mod support;
use codetether_goal_answer::{Journal as _, intercept};
use codetether_goal_core::AnswerReviewAction;
use support::{Input, Journal};

#[tokio::test]
async fn task_question_and_followups_hold_execution_until_explicit_resume() {
    for question in [
        "Why is that task done?",
        "what is left on this task",
        "/ask Why?",
    ] {
        Journal::reset();
        let mut app = Input {
            text: question.into(),
            ..Input::default()
        };
        assert!(intercept(&mut app).await, "question not held: {question}");
        assert!(app.cancelled);
        let review = Journal::read("session").unwrap().answer_review.unwrap();
        Journal::record("session", "g", &review.id, AnswerReviewAction::Answered)
            .await
            .unwrap();
        assert!(Journal::held("session"), "answer must not resume work");
        for followup in [
            "/ask Explain that result",
            "That does not answer my question",
        ] {
            app.text = followup.into();
            assert!(intercept(&mut app).await);
            assert!(app.text.is_empty());
            assert!(Journal::held("session"));
            assert!(!app.restarted);
        }
        app.text = "/continue".into();
        assert!(intercept(&mut app).await);
        assert!(app.restarted);
        assert!(!Journal::held("session"));
    }
}
