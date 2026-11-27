//! Preserve aggregate stage measurements before releasing transient progress.
use super::{Counter, Measure, histogram, increment};
use codetether_review_progress::{ProgressEvent, ReviewStage as S, Timings};
pub(crate) fn terminal(event: &ProgressEvent, timing: Timings) {
    let outcome = match event.stage {
        S::Passed => Counter::Passed,
        S::Failed => Counter::Failed,
        S::Unavailable => Counter::Unavailable,
        S::Cancelled => Counter::Cancelled,
        S::Stale => Counter::Stale,
        S::Admitted
        | S::Queued
        | S::Snapshot
        | S::ProviderResolution
        | S::ReviewStarted
        | S::RequirementStarted
        | S::ToolStarted
        | S::ToolFinished
        | S::RequirementResult
        | S::Finalizing => return,
    };
    increment(outcome);
    for (kind, elapsed) in [
        (Measure::Queue, timing.queue_ms),
        (Measure::Snapshot, timing.snapshot_ms),
        (Measure::Provider, timing.provider_ms),
        (Measure::Model, timing.model_ms),
        (Measure::Tool, timing.tool_ms),
        (Measure::Receipt, timing.receipt_ms),
        (Measure::Finalization, timing.finalize_ms),
        (Measure::Total, event.elapsed_ms),
    ] {
        histogram::record(kind, elapsed);
    }
}
