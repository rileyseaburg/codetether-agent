//! Include unfinished saved work when opposing a blocked claim.
use codetether_goal_core::{SessionTaskStatus, TaskState};
use codetether_goal_verification::VerificationRequest;
pub(super) fn append(request: &mut VerificationRequest, state: &TaskState) {
    let mut tasks: Vec<_> = state
        .tasks
        .values()
        .filter(|task| {
            matches!(
                task.status,
                SessionTaskStatus::Pending
                    | SessionTaskStatus::InProgress
                    | SessionTaskStatus::Blocked
            )
        })
        .map(|task| task.content.clone())
        .collect();
    tasks.sort();
    for task in tasks {
        if !request.success_criteria.contains(&task) {
            request.success_criteria.push(task);
        }
    }
}
