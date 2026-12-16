use super::*;

fn call(id: &str) -> ContentPart {
    ContentPart::ToolCall {
        id: id.into(),
        name: "read".into(),
        arguments: "{}".into(),
        thought_signature: None,
    }
}

fn result(id: &str) -> Message {
    Message {
        role: Role::Tool,
        content: vec![ContentPart::ToolResult {
            tool_call_id: id.into(),
            content: "ok".into(),
        }],
    }
}

#[test]
fn only_complete_tool_rounds_can_extend_a_cached_selection() {
    let start = Message {
        role: Role::Assistant,
        content: vec![call("a"), call("b")],
    };
    let mut tail = vec![start.clone(), result("b")];
    assert!(!complete(&tail));
    tail.push(result("a"));
    assert!(complete(&tail));
    tail.push(Message {
        role: Role::User,
        content: vec![],
    });
    assert!(!complete(&tail));
    assert!(!complete(&[start, result("b"), result("b")]));
    assert!(!complete(&[result("missing")]));
    assert!(!complete(&[Message {
        role: Role::Tool,
        content: Vec::new()
    }]));
}
