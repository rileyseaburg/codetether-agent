//! The recovery budget must reflect actual outcomes, including false results.
use codetether_provider_core::{ContentPart, Message, Role};
use codetether_repeat_guard::ProgressLedger;

#[test]
fn failed_repeated_and_waiting_tools_are_distinct() {
    let mut ledger = ProgressLedger::default();
    for (tool, success) in [
        ("edit", false),
        ("read", true),
        ("read", true),
        ("wait", true),
    ] {
        let call = ContentPart::ToolCall {
            id: "id".into(),
            name: tool.into(),
            arguments: "{}".into(),
            thought_signature: None,
        };
        ledger.observe_message(
            &Message {
                role: Role::Assistant,
                content: vec![call],
            },
            1,
        );
        ledger.observe_outcome("id", "result", success, 2);
    }
    assert_eq!(ledger.step.successes, 2);
    assert_eq!(ledger.step.discoveries, 1);
    assert_eq!(ledger.step.waits, 1);
}
