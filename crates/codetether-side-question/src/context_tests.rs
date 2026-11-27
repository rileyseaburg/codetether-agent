use super::*;
fn text(role: Role, text: String) -> Message {
    Message {
        role,
        content: vec![ContentPart::Text { text }],
    }
}
#[test]
fn huge_history_is_bounded_without_changing_the_question_or_source() {
    let mut history = vec![text(Role::Assistant, "old output ".repeat(100)); 6000];
    history.push(text(Role::User, "Explain why Terraform is needed".into()));
    let question = "What changes does it make?";
    let request = select(&history, "gpt-6-astra", text(Role::User, question.into())).unwrap();
    let serialized = serde_json::to_string(&request).unwrap();
    assert!(serialized.len() < 27_000);
    assert!(serialized.contains("Explain why Terraform is needed"));
    assert!(
        matches!(&request.last().unwrap().content[0], ContentPart::Text { text } if text == question)
    );
    assert_eq!(history.len(), 6001);
    assert!(matches!(&history[0].content[0], ContentPart::Text { text } if text.len() == 1100));
}
#[test]
fn tool_history_is_textual_and_opaque_payloads_are_not_copied() {
    let history = vec![Message {
        role: Role::Tool,
        content: vec![
            ContentPart::ToolResult {
                tool_call_id: "old".into(),
                content: "🦀".repeat(5000),
            },
            ContentPart::Thinking {
                text: "private reasoning".into(),
                signature: Some("opaque".repeat(100_000)),
            },
            ContentPart::Image {
                url: "data:very-large-image".into(),
                mime_type: None,
            },
        ],
    }];
    let request = select(&history, "unknown", text(Role::User, "Explain".into())).unwrap();
    assert!(
        request
            .iter()
            .flat_map(|m| &m.content)
            .all(|p| matches!(p, ContentPart::Text { .. }))
    );
    let serialized = serde_json::to_string(&request).unwrap();
    assert!(serialized.contains("excerpt truncated"));
    assert!(!serialized.contains("private reasoning"));
    assert!(!serialized.contains("data:very-large-image"));
}
#[test]
fn oversized_question_is_rejected_without_silent_truncation() {
    assert!(select(&[], "unknown", text(Role::User, "x".repeat(25_000))).is_err());
}
