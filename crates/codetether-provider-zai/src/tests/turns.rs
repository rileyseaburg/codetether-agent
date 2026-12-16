//! Current-turn thinking policy and replay.
use super::request;
use crate::{
    ContentPart, Message, Role, thinking::should_disable_thinking_for_request as disabled,
};

#[test]
fn only_current_user_controls_thinking() {
    let mut req = request("say only yes", 200);
    assert!(disabled(&req));
    req.messages.extend(request(&"a".repeat(513), 200).messages);
    let mut hint = request("return exactly one word", 200).messages.remove(0);
    hint.role = Role::Developer;
    req.messages.push(hint);
    assert!(!disabled(&req));
    req.messages.extend(request("hello", 200).messages);
    assert!(disabled(&req));
    req.model = "glm-5.4".into();
    assert!(!disabled(&req));
}

#[test]
fn reasoning_only_history_stays_out_of_visible_text() {
    let message = Message {
        role: Role::Assistant,
        content: vec![ContentPart::Thinking {
            text: "hidden".into(),
            signature: None,
        }],
    };
    let wire = crate::messages::convert(&[message], true);
    assert_eq!(wire[0]["reasoning_content"], "hidden");
    assert_ne!(wire[0]["content"], "hidden");
}
