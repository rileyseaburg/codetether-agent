mod support;
use codetether_goal_answer::intercept;
use support::{Input, Journal};

#[tokio::test]
async fn ordinary_work_instructions_still_steer_without_a_question_hold() {
    for text in [
        "use the cloned repos",
        "implement the next task",
        "/goal inspect",
        "!ls",
    ] {
        Journal::reset();
        let mut app = Input {
            text: text.into(),
            ..Input::default()
        };
        assert!(!intercept(&mut app).await);
        assert!(!app.cancelled);
        assert_eq!(app.text, text);
    }
}
