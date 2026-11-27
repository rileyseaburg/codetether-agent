//! Derive scope from current durable tasks, never from the latest chat message.
use crate::scope_item::ScopeItem;
use codetether_goal_core::{SessionTaskStatus, TaskState};
pub(super) fn items(state: &TaskState) -> Vec<ScopeItem> {
    let mut items: Vec<_> = state
        .tasks
        .values()
        .filter_map(|task| {
            let status = match task.status {
                SessionTaskStatus::Pending | SessionTaskStatus::InProgress => "pending",
                SessionTaskStatus::Blocked => "blocked",
                SessionTaskStatus::Done => "reported-done",
                SessionTaskStatus::Cancelled => return None,
            };
            Some(ScopeItem::new(task.content.clone(), status.into(), &[]))
        })
        .collect();
    items.sort_by(|a, b| a.deliverable.cmp(&b.deliverable));
    if let Some(goal) = &state.goal {
        for criterion in &goal.success_criteria {
            if !items.iter().any(|item| item.deliverable == *criterion) {
                items.push(ScopeItem::new(criterion.clone(), "unverified".into(), &[]));
            }
        }
    }
    items
}

#[cfg(test)]
#[path = "task_scope_tests.rs"]
mod tests;
