//! Safe latest-execution progress, separate from durable task review state.
use super::{Counts, ReviewStage, ToolKind};
use serde::Serialize;
/// Finite metadata for one verifier execution, never a task-completion receipt.
/// Elapsed times use a monotonic clock; wall-clock identity lives on Observation.
/// # Examples
/// ```
/// let snapshot = codetether_verifier_state::observation::ProgressSnapshot::default();
/// assert_eq!(snapshot.sequence, 1);
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct ProgressSnapshot {
    /// Monotonically increasing within this execution only.
    pub sequence: u64,
    /// Current finite stage; terminal labels describe the reviewer, not the task.
    pub stage: ReviewStage,
    /// Total monotonic elapsed milliseconds.
    pub elapsed_ms: u64,
    /// Monotonic milliseconds in the current stage.
    pub stage_elapsed_ms: u64,
    /// Whether this publication only signals liveness.
    pub heartbeat: bool,
    /// Coarse category; never an arbitrary tool name or command.
    pub tool: Option<ToolKind>,
    /// Observed event counts; dropped upstream events can undercount tools.
    pub counts: Counts,
}
impl Default for ProgressSnapshot {
    fn default() -> Self {
        Self {
            sequence: 1,
            stage: ReviewStage::ProviderResolution,
            elapsed_ms: 0,
            stage_elapsed_ms: 0,
            heartbeat: false,
            tool: None,
            counts: Counts::default(),
        }
    }
}
