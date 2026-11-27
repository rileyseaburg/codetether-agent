use crate::support::*;

#[test]
fn alternating_polls_stay_blocked_after_their_own_denial_and_reload() {
    let mut ledger = Ledger::default();
    for i in 0..4 {
        outcome(&mut ledger, i * 2, "get_goal", json!({}), true, "null");
        outcome(
            &mut ledger,
            i * 2 + 1,
            "session_task",
            json!({"action":"list"}),
            true,
            "tasks",
        );
    }
    let reason = ledger.blocked_edit("get_goal", &json!({})).unwrap();
    let novel = ledger.novel_observations;
    outcome(
        &mut ledger,
        9,
        "get_goal",
        json!({}),
        false,
        &format!("Error: {reason}"),
    );
    ledger = serde_json::from_str(&serde_json::to_string(&ledger).unwrap()).unwrap();
    ledger.take_review(1);
    ledger.take_nudge(1);
    ledger.human_input(&text(
        "Continue this live CodeTether run from its structured checkpoint.\n...",
    ));
    assert_eq!(ledger.novel_observations, novel);
    assert!(ledger.blocked_edit("get_goal", &json!({})).is_some());
    assert!(
        ledger
            .blocked_edit("session_task", &json!({"action":"list"}))
            .is_some()
    );
    assert!(ledger.blocked_edit("question", &json!({})).is_none());
    assert!(
        ledger
            .blocked_edit("read", &json!({"path":"source"}))
            .is_none()
    );
    assert!(ledger.blocked_edit("write_stdin", &json!({})).is_none());
    outcome(
        &mut ledger,
        10,
        "session_task",
        json!({"action":"task_status"}),
        true,
        "task changed",
    );
    assert!(ledger.blocked_edit("get_goal", &json!({})).is_none());
}

#[test]
fn inert_arguments_cannot_evade_the_state_poll_limit() {
    let mut ledger = Ledger::default();
    for i in 0..3 {
        outcome(&mut ledger, i, "get_goal", json!({"noise":i}), true, "null");
    }
    assert!(
        ledger
            .blocked_edit("get_goal", &json!({"noise":99}))
            .is_some()
    );
}
