use codetether_evidence_ledger::{ledger, retained_scope};
use codetether_provider_core::{ContentPart, Message, Role};
fn user(text: &str) -> Message {
    Message {
        role: Role::User,
        content: vec![ContentPart::Text { text: text.into() }],
    }
}
#[test]
fn followup_and_window_reload_preserve_unverified_scope() {
    let original = user("- Push approval requests\n- Verify photo-triggered delivery");
    let ledger = ledger::build("s", &[original, user("continue")]);
    assert_eq!(ledger.items.len(), 2);
    let mut tail = ledger::build("s", &[user("what is next?")]);
    retained_scope::merge(&mut tail, ledger);
    assert_eq!(tail.items.len(), 2);
    assert!(
        tail.items
            .iter()
            .all(|item| item.status == "pending" && item.evidence.is_empty())
    );
    retained_scope::merge(
        &mut tail,
        ledger::build("other", &[user("- Foreign scope")]),
    );
    assert_eq!(tail.items.len(), 2);
}
#[test]
fn quoted_diff_and_code_cannot_become_deliverables_or_proof() {
    let ledger = ledger::build(
        "s",
        &[
            user("diff --git a/x b/x\n* const booking = {rows: 1};"),
            user("```js\n* const booking = {rows: 1};\n```\n- Implement approval"),
            user("completed; 1 rows; path/to/trace.zip"),
        ],
    );
    assert_eq!(ledger.items.len(), 1);
    assert_eq!(ledger.items[0].deliverable, "Implement approval");
    assert_eq!(ledger.items[0].status, "pending");
    assert!(ledger.evidence.is_empty());
}

#[path = "scope_cases/long_history.rs"]
mod long_history;
