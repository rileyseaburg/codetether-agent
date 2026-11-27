//! Durable review results, distinct from transport success or telemetry.
use crate::ReviewProtocol;
use serde::{Deserialize, Serialize};

/// Current completion projection returned by an authenticated review owner.
///
/// A historical passing verdict is not current completion after a task changes.
/// # Examples
/// Interpret `Completion::Pending` as unfinished work, never as approval.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Completion {
    /// The reviewed revision is still the current completed task.
    Complete,
    /// Independent review is still active.
    Pending,
    /// No current verified completion was established.
    NotComplete,
}

/// A durable review and current task projection; not a new execution request.
/// # Examples
/// Poll the same `review_id` while `completion` is `Completion::Pending`.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReviewResult {
    /// Negotiated wire contract.
    pub protocol: ReviewProtocol,
    /// Current task completion, not merely the historical reviewer verdict.
    pub completion: Completion,
    /// Durable review identity.
    pub review_id: String,
    /// Original idempotency key.
    pub request_id: String,
    /// Task within the authenticated journal.
    pub task_id: String,
    /// Durable lifecycle state in snake case.
    pub review_state: String,
    /// Retained independent report or diagnostic, if any.
    pub report: Option<String>,
    /// Current task status in snake case, absent only if the task is missing.
    pub task_status: Option<String>,
    /// Current task event revision.
    pub task_revision: u64,
    /// Revision reviewed by this historical result.
    pub reviewed_task_revision: u64,
    /// Suggested polling delay; does not extend any execution deadline.
    pub retry_after_ms: u64,
    /// Non-authoritative visibility; absent in older v2 replies.
    #[serde(default)]
    pub observation: crate::ReviewObservation,
}
