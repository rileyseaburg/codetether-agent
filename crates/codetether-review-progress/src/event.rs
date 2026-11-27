//! Safe, serializable snapshots; never authoritative completion records.
use crate::{Counts, Id, ReviewStage, ToolKind};
use serde::{Deserialize, Serialize};
/// Latest state of one admitted review, with a per-review monotonic sequence.
/// Wall timestamps are an admission wall-clock anchor plus monotonic elapsed time.
/// They intentionally do not jump when the system wall clock changes.
/// # Examples
/// ```
/// use codetether_review_progress::{Id, ProgressHub};
/// let hub = ProgressHub::new(1, 2).unwrap();
/// let event = hub.admit(Id::new("r").unwrap(), Id::new("t").unwrap()).unwrap();
/// assert_eq!(event.sequence, 1);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ProgressEvent {
    /// Opaque review identity, not a metric label.
    pub review_id: Id,
    /// Opaque task identity, not a metric label.
    pub task_id: Id,
    /// Sequence starting at one; heartbeats also advance it.
    pub sequence: u64,
    /// Most recently observed stage.
    pub stage: ReviewStage,
    /// Unix milliseconds at admission.
    pub started_at_ms: u64,
    /// Derived wall timestamp of the latest stage transition.
    pub stage_started_at_ms: u64,
    /// Derived wall timestamp at publication.
    pub emitted_at_ms: u64,
    /// Monotonic total elapsed milliseconds.
    pub elapsed_ms: u64,
    /// Monotonic elapsed milliseconds since the last explicit stage update.
    pub stage_elapsed_ms: u64,
    /// True only for liveness updates without a stage transition.
    pub heartbeat: bool,
    /// Finite tool category; no tool command/name/output string is accepted.
    pub tool: Option<ToolKind>,
    /// Current progress counts.
    pub counts: Counts,
}
