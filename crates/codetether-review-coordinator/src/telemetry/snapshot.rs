//! Read-only metrics export; taking a snapshot cannot alter review state.
use super::{BOUNDS, COUNTERS, CounterSnapshot, HISTOGRAMS, TelemetrySnapshot, kinds};
use std::sync::atomic::Ordering;
/// Read bounded, identifier-free, process-local review measurements.
/// # Arguments
/// None. This reports only this process, not other services or prior executions.
/// # Returns
/// Ten latency distributions and nine counters. Concurrent updates can appear
/// in adjacent reads; this diagnostic snapshot is not transactionally atomic.
/// # Examples
/// Serialize `codetether_review_coordinator::telemetry::snapshot()` from an
/// existing authenticated operator exporter, not an unauthenticated route.
pub fn snapshot() -> TelemetrySnapshot {
    TelemetrySnapshot {
        upper_bounds_ms: BOUNDS,
        latencies: kinds::MEASURES
            .iter()
            .map(|kind| HISTOGRAMS[*kind as usize].snapshot(kind.label()))
            .collect(),
        counters: kinds::COUNTERS
            .iter()
            .map(|kind| CounterSnapshot {
                outcome: kind.label(),
                count: COUNTERS[*kind as usize].load(Ordering::Relaxed),
            })
            .collect(),
    }
}
