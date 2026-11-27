use super::*;
use codetether_goal_core::Task;
#[test]
fn saved_tasks_keep_scope_and_cancellations_without_minting_proof() {
    let mut state = TaskState::default();
    for (id, content, status) in [
        ("old", "Superseded plan", SessionTaskStatus::Cancelled),
        (
            "new",
            "Current acceptance criterion",
            SessionTaskStatus::InProgress,
        ),
        ("done", "Earlier reported result", SessionTaskStatus::Done),
    ] {
        state.tasks.insert(
            id.into(),
            Task {
                id: id.into(),
                content: content.into(),
                status,
                parent_id: None,
                last_note: None,
            },
        );
    }
    let scope = items(&state);
    assert_eq!(scope.len(), 2);
    assert!(
        scope
            .iter()
            .any(|item| item.deliverable == "Current acceptance criterion")
    );
    assert!(!scope.iter().any(|item| item.status == "proven"));
    assert!(scope.iter().all(|item| item.evidence.is_empty()));
}
