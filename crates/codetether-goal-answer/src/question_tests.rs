#[test]
fn work_instructions_do_not_request_an_answer_hold() {
    for input in [
        "use the cloned repos",
        "stop",
        "continue",
        "",
        "/ask",
        "/asking why",
    ] {
        assert_eq!(super::parse(input), None);
    }
    assert_eq!(super::parse("/ask Why?"), Some("Why?"));
}

#[test]
fn ordinary_questions_request_an_answer_hold() {
    for input in [
        "Why?",
        "what remains on this task",
        "Task finished?",
        "Explain the result",
    ] {
        assert_eq!(super::parse(input), Some(input));
    }
}
