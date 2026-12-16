use super::Message;

#[test]
fn whole_greetings_only() {
    for greeting in ["hello", " HI! ", "Hello there...", "👋"] {
        assert!(Message::is_greeting_text(greeting));
    }
    for task in [
        "",
        "!!!",
        "hi\nfix a.rs",
        "hey, run tests",
        "history",
        "hello.rs",
        "hello /goal",
    ] {
        assert!(!Message::is_greeting_text(task));
    }
}
