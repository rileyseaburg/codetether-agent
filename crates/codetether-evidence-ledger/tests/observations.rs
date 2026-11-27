use codetether_evidence_ledger::ledger;
use codetether_provider_core::{ContentPart, Message, Role};
#[test]
fn real_tool_output_is_only_a_sourced_hint_not_global_proof() {
    let messages = vec![
        Message {
            role: Role::User,
            content: vec![ContentPart::Text {
                text: "- Deliver email\n- Verify photos".into(),
            }],
        },
        Message {
            role: Role::Assistant,
            content: vec![ContentPart::ToolCall {
                id: "read-1".into(),
                name: "read".into(),
                arguments: "{}".into(),
                thought_signature: None,
            }],
        },
        Message {
            role: Role::Tool,
            content: vec![ContentPart::ToolResult {
                tool_call_id: "read-1".into(),
                content: "Example: rows completed; path/to/trace.zip".into(),
            }],
        },
    ];
    let result = ledger::build("s", &messages);
    assert!(!result.evidence.is_empty());
    for record in &result.evidence {
        assert_eq!(record.level, "unverified");
        assert_eq!(record.source_tool.as_deref(), Some("read"));
        assert_eq!(record.tool_call_id.as_deref(), Some("read-1"));
    }
    assert!(
        result
            .items
            .iter()
            .all(|item| item.status == "pending" && item.evidence.is_empty())
    );
}
