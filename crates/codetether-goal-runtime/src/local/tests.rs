use super::*;
use codetether_goal_core::Task;

#[test]
fn bounded_queue_does_not_evict_active_work() {
    let mut state = TaskState::default();
    for (id, status) in [
        ("a", SessionTaskStatus::Pending),
        ("b", SessionTaskStatus::InProgress),
    ] {
        state.tasks.insert(
            id.into(),
            Task {
                id: id.into(),
                status,
                content: id.repeat(5000),
                parent_id: None,
                last_note: None,
            },
        );
    }
    let prompt = render("stable".into(), state);
    assert!(!prompt.contains(&"a".repeat(5000)));
    assert!(prompt.contains(&"b".repeat(5000)));
    assert!(prompt.contains("Pending work omitted from this view"));
    assert_eq!(runtime_context::split(&prompt).0, "stable");
}
