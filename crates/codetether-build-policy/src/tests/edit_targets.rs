//! Avoid requesting changes on read-only or hypothetical turns.
use crate::edit_targets;
use codetether_provider_core::{ContentPart, Message, Role};

#[test]
fn edit_intent_is_scoped_to_user_request() {
    let dir = tempfile::tempdir().unwrap();
    let root = dir.path();
    std::fs::write(root.join("fix.rs"), "before").unwrap();
    let targets = |s: &str| {
        edit_targets(
            &[Message {
                role: Role::User,
                content: vec![ContentPart::Text { text: s.into() }],
            }],
            root,
        )
    };
    for text in [
        "What would you change in fix.rs?",
        "Investigate fix.rs",
        "Do not edit fix.rs",
        "Explain how to fix fix.rs",
        "Please edit fix.rs (dry run)",
    ] {
        assert!(targets(text).is_empty(), "{text}");
    }
    assert_eq!(targets("Create new.rs"), [root.join("new.rs")]);
    assert_eq!(
        targets("Could you please update fix.rs?"),
        [root.join("fix.rs")]
    );
}
