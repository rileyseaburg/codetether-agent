//! Shared BDD/TDD instructions reach both session and delegated prompt paths.

use codetether_goal_runtime::turn_instructions::append;

#[test]
fn software_contract_survives_existing_goal_instructions_and_repeated_turns() {
    let base = include_str!("../src/turn_instructions.md");
    let prompt = append(base.into());
    for requirement in [
        "BDD",
        "TDD",
        "Given",
        "When",
        "Then",
        "before changing implementation code",
        "task_add",
        "parent_id",
        "Red",
        "Green",
        "Refactor",
        "not-run",
        "revised requirement",
    ] {
        assert!(prompt.contains(requirement), "missing: {requirement}");
    }
    assert!(prompt.starts_with(base));
    assert_eq!(append(prompt.clone()), prompt);
}

#[test]
fn software_contract_is_available_without_creating_a_goal_or_task() {
    struct Journal;
    impl codetether_goal_runtime::Journal for Journal {
        fn for_session(path: &str) -> anyhow::Result<codetether_goal_core::TaskLog> {
            Ok(codetether_goal_core::TaskLog::at(path))
        }
    }
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("session.tasks.jsonl");
    let prompt =
        codetether_goal_runtime::compose::<Journal>("Project rules", path.to_str().unwrap());
    assert!(prompt.contains("BDD"));
    assert!(prompt.contains("TDD"));
    assert!(prompt.starts_with("Project rules"));
    assert!(!path.exists());
}
