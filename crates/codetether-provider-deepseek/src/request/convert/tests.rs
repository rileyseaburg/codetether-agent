//! DeepSeek validates the complete history before starting a stream.
use super::*;

fn call(id: &str) -> ContentPart {
    ContentPart::ToolCall {
        id: id.into(),
        name: "exec_command".into(),
        arguments: "{}".into(),
        thought_signature: None,
    }
}

fn reply(id: &str, value: &str) -> ContentPart {
    ContentPart::ToolResult {
        tool_call_id: id.into(),
        content: value.into(),
    }
}

fn text(s: &str) -> ContentPart {
    ContentPart::Text { text: s.into() }
}

#[test]
fn interrupted_call_is_answered_before_next_turn_without_mutating_history() {
    let history = [
        Message {
            role: Role::Assistant,
            content: vec![call("a"), call("b")],
        },
        Message {
            role: Role::Tool,
            content: vec![reply("a", "exit code 1")],
        },
        Message {
            role: Role::User,
            content: vec![text("?")],
        },
    ];
    let wire = messages(&history);
    assert_eq!(wire[0]["reasoning_content"], "");
    assert_eq!(
        wire[1],
        json!({"role":"tool","tool_call_id":"a","content":"exit code 1"})
    );
    assert_eq!(wire[2]["role"], "tool");
    assert_eq!(wire[2]["tool_call_id"], "b");
    assert!(
        wire[2]["content"]
            .as_str()
            .unwrap()
            .contains("No tool result")
    );
    assert_eq!(wire[3], json!({"role":"user","content":"?"}));
    assert_eq!(history[1].content.len(), 1);
}

#[test]
fn late_packed_results_preserve_reasoning_and_match_ids_once() {
    let wire = messages(&[
        Message {
            role: Role::Tool,
            content: vec![reply("a", "orphan")],
        },
        Message {
            role: Role::Assistant,
            content: vec![
                ContentPart::Thinking {
                    text: "plan".into(),
                    signature: None,
                },
                call("a"),
                call("a"),
                call("b"),
            ],
        },
        Message {
            role: Role::User,
            content: vec![text("continue")],
        },
        Message {
            role: Role::Tool,
            content: vec![
                text("note"),
                reply("b", "B"),
                reply("a", "A"),
                reply("a", "duplicate"),
            ],
        },
        Message {
            role: Role::Tool,
            content: vec![],
        },
        Message {
            role: Role::Assistant,
            content: vec![call("a")],
        },
        Message {
            role: Role::Tool,
            content: vec![reply("a", "new")],
        },
    ]);
    assert_eq!(wire.len(), 6);
    assert_eq!(wire[0]["tool_calls"].as_array().unwrap().len(), 2);
    assert_eq!(wire[0]["reasoning_content"], "plan");
    assert_eq!(wire[1]["content"], "A");
    assert_eq!(wire[2]["content"], "B");
    assert_eq!(wire[3]["content"], "continue");
    assert_eq!(wire[5]["content"], "new");
}

#[test]
fn unanswered_tail_is_closed() {
    let wire = messages(&[Message {
        role: Role::Assistant,
        content: vec![call("x")],
    }]);
    assert_eq!(wire.len(), 2);
    assert_eq!(wire[1]["tool_call_id"], "x");
}
