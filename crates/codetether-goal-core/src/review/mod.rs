//! Durable task review admission, fenced transitions, and replay validation.
//!
//! [`admit`] and [`transition`] return records for [`ReviewEvent`]. The caller
//! must serialize read/validate/append with its storage lock; pure helpers do
//! not supply authorization or synchronization. Only valid passing event replay
//! completes a task. Local journal files remain writable by their owner.
mod admission;
mod admission_check;
mod build;
mod event;
mod fields;
mod fold;
mod identity;
mod lease;
mod legacy_fence;
mod projection;
mod record;
mod request;
mod rules;
mod status;
mod transition;
use crate::TaskState;
pub use event::{REVIEW_SCHEMA_VERSION, ReviewEvent};
pub(crate) use fold::apply;
pub use legacy_fence::LegacyCompletionFence;
pub use projection::project;
pub use record::ReviewRecord;
pub use request::ReviewRequest;
pub use status::ReviewStatus;
pub use transition::transition;

/// Return the task's event revision, or zero for an unknown/legacy task.
/// # Arguments
/// `state` is the folded journal and `id` is the stable task identity.
/// # Returns
/// Number of task-changing events; saturated revisions cannot admit new reviews.
/// # Examples
/// ```
/// use codetether_goal_core::{TaskState, review::task_revision};
/// assert_eq!(task_revision(&TaskState::default(), "missing"), 0);
/// ```
pub fn task_revision(state: &TaskState, id: &str) -> u64 {
    state.task_revisions.get(id).copied().unwrap_or(0)
}
pub(crate) fn advance(state: &mut TaskState, id: &str) {
    let revision = state.task_revisions.entry(id.into()).or_default();
    *revision = revision.saturating_add(1);
}

/// Admit a queued job or return the record for an identical retry.
/// # Arguments
/// `state` is the current journal; `request` is immutable; `now` is UTC milliseconds.
/// # Returns
/// A queued record for a new request, or the existing job regardless of its state.
/// # Errors
/// Rejects missing/terminal tasks, stale revisions, expired requests, empty inputs,
/// identity conflicts, and another active review for the same task.
/// # Examples
/// ```
/// use codetether_goal_core::{TaskState, review::{admit, ReviewRequest}};
/// let request = ReviewRequest { request_id: "r".into(), task_id: "absent".into(),
///     expected_revision: 0, evidence: "tests".into(), workspace: "/repo".into(),
///     policy: "v2".into(), deadline_ms: 1000, session_id: "s".into() };
/// assert!(admit(&TaskState::default(), &request, 0).is_err());
/// ```
pub fn admit(state: &TaskState, request: &ReviewRequest, now: i64) -> anyhow::Result<ReviewRecord> {
    admission::run(state, request, now)
}
