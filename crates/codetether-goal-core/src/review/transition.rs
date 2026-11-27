//! Public pure transition API; the caller persists its returned record.
use super::{ReviewRecord, ReviewStatus, build, rules};
use crate::TaskState;
use anyhow::{Result, anyhow};

/// Validate a worker update without mutating state or writing a journal.
///
/// # Arguments
/// `state` and `id` select a durable job. `lease` is the current generation,
/// except claiming Queued -> Running requires the next generation. `status`
/// selects the transition. Optional fields update the record; `None` retains
/// existing values. Bound input/verifier identities cannot change within a
/// lease. Requeue clears all three optional fields. `now` is UTC milliseconds.
/// # Returns
/// A new record for one [`super::ReviewEvent`].
/// # Errors
/// Rejects unknown jobs, terminal jobs, invalid transitions, stale leases/tasks,
/// expired deadlines, changing bindings, or incomplete passing verdicts.
/// Cancellation, unavailability, and stale cleanup remain possible after expiry.
/// # Examples
/// ```
/// use codetether_goal_core::{TaskState, review::{transition, ReviewStatus}};
/// assert!(transition(&TaskState::default(), "missing", 1, ReviewStatus::Running,
///     None, None, None, 0).is_err());
/// ```
#[allow(clippy::too_many_arguments)] // Stable coordinator-facing contract.
pub fn transition(
    state: &TaskState,
    id: &str,
    lease: u64,
    status: ReviewStatus,
    input_digest: Option<String>,
    report: Option<String>,
    verifier: Option<String>,
    now: i64,
) -> Result<ReviewRecord> {
    let old = state
        .reviews
        .get(id)
        .ok_or_else(|| anyhow!("REVIEW_NOT_FOUND"))?;
    rules::check(state, old, status, now)?;
    build::record(old, lease, status, (input_digest, report, verifier), now)
}
