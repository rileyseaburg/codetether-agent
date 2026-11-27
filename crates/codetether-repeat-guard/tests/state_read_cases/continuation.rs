use crate::support::*;
#[test]
fn external_waits_and_human_corrections_still_work() {
    let mut ledger = Ledger::default();
    for i in 0..4 {
        outcome(
            &mut ledger,
            i,
            "session_task",
            json!({"action":"list"}),
            true,
            "same tasks",
        );
    }
    assert!(
        ledger
            .blocked_edit("session_task", &json!({"action":"list"}))
            .is_some()
    );
    assert!(ledger.blocked_edit("write_stdin", &json!({})).is_none());
    ledger.human_input(&text("I updated the task; read it again"));
    assert!(
        ledger
            .blocked_edit("session_task", &json!({"action":"list"}))
            .is_none()
    );
}
