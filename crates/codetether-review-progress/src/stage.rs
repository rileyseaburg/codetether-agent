//! Finite review lifecycle labels, suitable for bounded-cardinality telemetry.
use serde::{Deserialize, Serialize};
/// An observed review stage; this telemetry does not authorize task completion.
/// # Examples
/// ```
/// use codetether_review_progress::ReviewStage;
/// match ReviewStage::Passed {
///     ReviewStage::Passed => assert!(ReviewStage::Passed.is_terminal()),
///     _ => unreachable!(),
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ReviewStage {
    /// Admission completed.
    Admitted,
    /// Waiting for a worker.
    Queued,
    /// Capturing review inputs.
    Snapshot,
    /// Resolving reviewer identity.
    ProviderResolution,
    /// Reviewer started.
    ReviewStarted,
    /// Reviewing one requirement.
    RequirementStarted,
    /// Executing a tool.
    ToolStarted,
    /// Returned from a tool to the model.
    ToolFinished,
    /// Checking or publishing a receipt.
    RequirementResult,
    /// Committing authoritative state elsewhere.
    Finalizing,
    /// Review succeeded.
    Passed,
    /// Review found unmet requirements.
    Failed,
    /// Review could not finish.
    Unavailable,
    /// Review was cancelled.
    Cancelled,
    /// Inputs or worker lease became stale.
    Stale,
}
