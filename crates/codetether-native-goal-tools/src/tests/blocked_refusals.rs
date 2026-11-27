//! Repeated claims and authorization waits never become goal-level stops.
use super::*;

#[tokio::test]
async fn authorization_wait_and_same_turn_retries_cannot_stop_goal() {
    let _lock = lock_env();
    let temp = tempfile::tempdir().unwrap();
    unsafe { std::env::set_var("CODETETHER_DATA_DIR", temp.path()) };
    seed("auth-wait").await;
    let mut input = args("auth-wait", "blocked");
    input.blocker_kind = Some("authorization".into());
    input.evidence = "Expired SPIRE enrollment; administrator must authorize renewal".into();
    let result = run_with(input, &Scripted("VERDICT: PASS")).await.unwrap();
    assert!(result.output.contains("GOAL_BLOCKED_SCOPE_REFUSED"));
    for _ in 0..5 {
        let result = run_with(args("auth-wait", "blocked"), &Scripted("VERDICT: PASS"))
            .await
            .unwrap();
        assert!(!result.success);
        assert!(result.output.contains("GOAL_BLOCKED_AUDIT_REQUIRED"));
    }
    assert_eq!(status("auth-wait").await, GoalStatus::Active);
    assert_eq!(
        crate::verdict_log::read("auth-wait").await.unwrap().len(),
        1
    );
    unsafe { std::env::remove_var("CODETETHER_DATA_DIR") };
}

#[tokio::test]
async fn resuming_starts_a_fresh_blocked_audit() {
    let _lock = lock_env();
    let temp = tempfile::tempdir().unwrap();
    unsafe { std::env::set_var("CODETETHER_DATA_DIR", temp.path()) };
    seed("resume-audit").await;
    let input = turns::ready("resume-audit").await;
    codetether_native_goals::runtime::set_status("resume-audit", GoalStatus::Active)
        .await
        .unwrap();
    let result = run_with(input, &Scripted("VERDICT: PASS")).await.unwrap();
    assert!(result.output.contains("GOAL_BLOCKED_AUDIT_REQUIRED"));
    assert_eq!(status("resume-audit").await, GoalStatus::Active);
    unsafe { std::env::remove_var("CODETETHER_DATA_DIR") };
}
