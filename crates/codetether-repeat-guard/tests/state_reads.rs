#[path = "state_read_cases/denial.rs"]
mod denial;
mod support;
use support::*;
#[test]
fn reviews_do_not_erase_repeated_state_reads_or_starve_nudges() {
    let mut ledger = Ledger::default();
    for i in 0..4 {
        outcome(&mut ledger, i, "get_goal", json!({}), true, "same goal");
        assert!(ledger.take_review(1).is_some());
    }
    assert!(ledger.stagnant_results >= 3);
    assert!(
        ledger
            .blocked_edit("get_goal", &json!({}))
            .unwrap()
            .contains("REPEATED_STATE_READ")
    );
    assert!(ledger.take_nudge(3).is_some());
    assert!(ledger.blocked_edit("get_goal", &json!({})).is_some());
    outcome(
        &mut ledger,
        5,
        "read",
        json!({"path":"new-evidence"}),
        true,
        "new result",
    );
    assert!(ledger.blocked_edit("get_goal", &json!({})).is_none());
}
#[path = "state_read_cases/continuation.rs"]
mod continuation;
