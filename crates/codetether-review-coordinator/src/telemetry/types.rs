//! Serializable operator snapshots containing fixed labels and numeric data only.
use serde::Serialize;
/// One operation's observed latency distribution in milliseconds.
/// # Examples
/// Export entries from `telemetry::snapshot().latencies` by `operation`.
#[derive(Debug, Clone, Serialize)]
pub struct LatencySnapshot {
    /// Fixed label, never a task, session or model identifier.
    pub operation: &'static str,
    /// Observed sample count, saturated instead of wrapping on overflow.
    pub samples: u64,
    /// Saturating sum of observed milliseconds.
    pub sum_ms: u64,
    /// Cumulative counts at the enclosing snapshot's inclusive upper bounds.
    pub buckets: [u64; 13],
}
/// An observed event count, not acceptance evidence.
/// # Examples
/// Export entries from `telemetry::snapshot().counters` by `outcome`.
#[derive(Debug, Clone, Serialize)]
pub struct CounterSnapshot {
    /// Fixed event label.
    pub outcome: &'static str,
    /// Saturating process-lifetime event count.
    pub count: u64,
}
/// Bounded process-lifetime measurements, reset on restart.
/// # Examples
/// Obtain through `codetether_review_coordinator::telemetry::snapshot()`.
#[derive(Debug, Clone, Serialize)]
pub struct TelemetrySnapshot {
    /// Inclusive upper bounds; `u64::MAX` is the overflow bucket.
    pub upper_bounds_ms: [u64; 13],
    /// One fixed entry per measured operation.
    pub latencies: Vec<LatencySnapshot>,
    /// One fixed entry per counted outcome.
    pub counters: Vec<CounterSnapshot>,
}
