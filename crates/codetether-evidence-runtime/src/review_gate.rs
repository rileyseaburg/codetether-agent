//! Mandatory review-state gating, independent of optional prose enforcement.
use codetether_goal_core::TaskState;

pub(super) fn notice(state: &TaskState) -> Option<String> {
    if !state.review_errors.is_empty() {
        return Some(
            "Task and goal completion cannot be verified because the task review history contains invalid transitions. The journal has not been changed; review its integrity before claiming completion."
                .into(),
        );
    }
    let pending = state
        .reviews
        .values()
        .filter(|review| review.status.is_active())
        .count();
    (pending != 0).then(|| {
        format!(
            "Independent task review is still pending ({pending} active). Task and goal completion are not verified. Finishing this response does not mark the work complete; use the existing review status to follow its outcome."
        )
    })
}
