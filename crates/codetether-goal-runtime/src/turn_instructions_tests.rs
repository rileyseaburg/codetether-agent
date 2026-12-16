//! Regression coverage for the shared turn-boundary goal contract.

use super::{INSTRUCTIONS, append};

#[test]
fn goal_contract_is_appended_once_without_losing_existing_rules() {
    let prompt = append("Existing project instructions".into());
    assert!(prompt.starts_with("Existing project instructions"));
    assert!(prompt.contains(INSTRUCTIONS.trim()));
    assert_eq!(append(prompt.clone()), prompt);
}

#[test]
fn existing_goal_heading_does_not_suppress_the_full_contract() {
    let base = "## Session Goal Maintenance — Every Turn\nCustom project rules";
    let prompt = append(base.into());
    assert!(prompt.starts_with(base));
    assert!(prompt.contains(INSTRUCTIONS.trim()));
}

#[test]
fn contract_requires_goal_and_progress_at_human_request_boundaries() {
    for required in [
        "once at the start of each human request",
        "not a new human request",
        "Do not repeat these reads",
        "request that authorization once",
        "`session_task` action `list`",
        "`get_goal`",
        "Before ending every turn",
        "Finishing all tasks does not complete the goal",
        "Human goal changes are authoritative",
        "all unfinished deliverables active",
        "independent verifier's decision",
        "reserve `create_goal` and budget changes for explicit user requests",
        "in your own session, not the parent's goal",
        "Never claim an update was saved without a successful tool result",
    ] {
        assert!(INSTRUCTIONS.contains(required), "missing: {required}");
    }
}

#[test]
fn idle_coding_contract_keeps_delivery_rules_and_can_gain_a_goal() {
    let base = super::append_development("Project rules".into());
    assert!(!base.contains("get_goal"));
    assert!(base.contains(super::DEVELOPMENT.trim()));
    let active = append(base);
    assert!(active.contains(INSTRUCTIONS.trim()));
    assert_eq!(active.matches(super::DEVELOPMENT.trim()).count(), 1);
}

#[test]
fn qwen4_local_coding_keeps_workflow_within_the_system_budget() {
    let identity = codetether_provider_core::request_identity::prompt("qwen4", "qwen4-35b");
    let base = "x".repeat(260);
    let prompt = super::local_coding(base.clone());
    assert!(prompt.starts_with(&base));
    assert!(identity.len() + prompt.len() < 1000);
    for required in [
        "session_task",
        "Given/When/Then",
        "evidence",
        "permissions",
        "review",
    ] {
        assert!(prompt.contains(required));
    }
}
