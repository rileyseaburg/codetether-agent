//! A `blocked` claim is rejected unless controlled opposition confirms it.

use super::run_with;
use codetether_native_approval::test_env::lock_env;
use codetether_native_goals::GoalStatus;

#[path = "update_run_fixtures.rs"]
mod fixtures;
use fixtures::{Scripted, args, seed, status};
#[path = "blocked_refusals.rs"]
mod refusals;
#[path = "blocked_turns.rs"]
mod turns;

#[tokio::test]
async fn opposed_blocked_claim_keeps_goal_active() {
    let _lock = lock_env();
    let temp = tempfile::tempdir().unwrap();
    unsafe { std::env::set_var("CODETETHER_DATA_DIR", temp.path()) };
    seed("blocked-opposed").await;
    let opposition =
        Scripted("WORKAROUND — dirty tree — push from a clean worktree\nVERDICT: FAIL");
    let result = run_with(turns::ready("blocked-opposed").await, &opposition)
        .await
        .unwrap();
    assert!(!result.success);
    assert!(result.output.contains("push from a clean worktree"));
    assert_eq!(status("blocked-opposed").await, GoalStatus::Active);
    unsafe { std::env::remove_var("CODETETHER_DATA_DIR") };
}

#[tokio::test]
async fn confirmed_blocker_marks_goal_blocked() {
    let _lock = lock_env();
    let temp = tempfile::tempdir().unwrap();
    unsafe { std::env::set_var("CODETETHER_DATA_DIR", temp.path()) };
    seed("blocked-confirmed").await;
    let opposition = Scripted(
        "CLASSIFICATION — external_outage\nREAL — service unavailable — independently confirmed refusal\nCOVERED — 1 — only remaining work requires the unavailable service\nVERDICT: PASS",
    );
    let result = run_with(turns::ready("blocked-confirmed").await, &opposition)
        .await
        .unwrap();
    assert!(result.success, "{}", result.output);
    assert_eq!(status("blocked-confirmed").await, GoalStatus::Blocked);
    unsafe { std::env::remove_var("CODETETHER_DATA_DIR") };
}
