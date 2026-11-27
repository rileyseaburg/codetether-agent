//! Exclusive stage dwell totals with eight fixed, identifier-free metric keys.
use crate::ReviewStage;
use serde::{Deserialize, Serialize};
/// Cumulative milliseconds observed at the most recent progress publication.
/// Tool intervals are aggregate stage dwell, not concurrent tool-span sums.
/// # Examples
/// ```
/// assert_eq!(codetether_review_progress::Timings::default().tool_ms, 0);
/// ```
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Timings {
    /// Admitted-stage dwell before queueing.
    pub admission_ms: u64,
    /// Queue dwell.
    pub queue_ms: u64,
    /// Snapshot capture dwell.
    pub snapshot_ms: u64,
    /// Provider/model identity resolution dwell.
    pub provider_ms: u64,
    /// Model/reviewer dwell outside explicit tools or receipt checks.
    pub model_ms: u64,
    /// Tool execution stage dwell.
    pub tool_ms: u64,
    /// Requirement result/receipt handling dwell.
    pub receipt_ms: u64,
    /// Finalization dwell.
    pub finalize_ms: u64,
}
impl Timings {
    pub(crate) fn add(&mut self, stage: ReviewStage, delta: u64) {
        use ReviewStage::*;
        let bucket = match stage {
            Admitted => &mut self.admission_ms,
            Queued => &mut self.queue_ms,
            Snapshot => &mut self.snapshot_ms,
            ProviderResolution => &mut self.provider_ms,
            ReviewStarted | RequirementStarted | ToolFinished => &mut self.model_ms,
            ToolStarted => &mut self.tool_ms,
            RequirementResult => &mut self.receipt_ms,
            Finalizing => &mut self.finalize_ms,
            Passed | Failed | Unavailable | Cancelled | Stale => return,
        };
        *bucket = bucket.saturating_add(delta);
    }
}
