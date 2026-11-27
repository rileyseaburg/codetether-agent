//! Exercise actual runtime continuation accounting before the independent audit.
use super::{
    fixtures::{Scripted, args},
    run_with,
};
use codetether_native_goals::runtime::next_message;

pub(super) async fn ready(session: &str) -> codetether_goal_tools::UpdateArgs {
    for turn in 1..=2 {
        let mut input = args(session, "blocked");
        input.evidence = format!("Independent service probe on turn {turn}: connection refused");
        let result = run_with(input, &Scripted("VERDICT: PASS")).await.unwrap();
        assert!(!result.success);
        assert!(result.output.contains("GOAL_BLOCKED_AUDIT_REQUIRED"));
        assert!(next_message(session).await.unwrap().is_some());
    }
    let mut input = args(session, "blocked");
    input.evidence =
        "Third probe: service still unavailable; all authorized alternatives exhausted".into();
    input
}
