//! Regression tests for the initial greeting request.
use super::*;

#[tokio::test]
async fn greeting_sends_only_system_and_user_once() {
    let answer = run(|i, request| {
        assert_eq!(i, 0);
        assert!(request.tools.is_empty());
        assert_eq!(request.messages.len(), 2);
        assert_eq!(request.messages[0].role, Role::System);
        assert!(matches!(&request.messages[0].content[..],
            [ContentPart::Text { text }] if text.len() < 256 && !text.contains("get_goal")));
        assert_eq!(request.messages[1].role, Role::User);
        vec![Text("Hello!".into())]
    })
    .await
    .unwrap();
    assert_eq!(answer, "Hello!");
}

#[tokio::test]
async fn steering_restores_normal_context() {
    let mut session = Session::new().await.unwrap();
    let greeting = crate::session::helper::request_state::greeting::current;
    for text in ["hello", "fix it"] {
        session.add_human_message(crate::provider::Message {
            role: Role::User,
            content: vec![ContentPart::Text { text: text.into() }],
        });
        assert_eq!(greeting(&session), text == "hello");
    }
}

#[tokio::test]
async fn active_goal_or_attachment_prevents_shortcut() {
    use crate::session::helper::request_state::greeting;
    let active = crate::session::tasks::answer_review_test_support::session().await;
    assert!(!greeting::eligible(&active, "hello"));
    let mut session = Session::new().await.unwrap();
    session.add_human_message(crate::provider::Message {
        role: Role::User,
        content: vec![
            ContentPart::Text {
                text: "hello".into(),
            },
            ContentPart::Image {
                url: "fixture".into(),
                mime_type: None,
            },
        ],
    });
    assert!(!greeting::current(&session));
}
