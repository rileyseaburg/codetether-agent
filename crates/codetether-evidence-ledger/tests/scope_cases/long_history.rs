use super::{ledger, user};
#[test]
fn original_numbered_requirements_survive_long_history_and_runtime_reminders() {
    let mut messages = vec![user("1. Approval must use photos\n2) Confirm delivery")];
    messages.extend((0..2500).map(|_| user("continue")));
    messages.push(user("Continue working toward the active thread goal.\n<objective>\n- Invented prerequisite\n</objective>"));
    let ledger = ledger::build("long", &messages);
    assert_eq!(ledger.items.len(), 2);
    assert_eq!(ledger.items[0].deliverable, "Approval must use photos");
}
