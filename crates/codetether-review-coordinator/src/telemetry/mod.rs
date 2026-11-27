//! Bounded process-local measurements with no user-controlled labels.
//!
//! [`snapshot`] serves an operator-owned metrics exporter. Counters reset at
//! restart and reads are approximate during concurrent updates. Timing buckets
//! include observed scheduler/control waits; they do not attribute a delay to
//! a particular provider. No journal writes or network calls occur here.
mod histogram;
mod kinds;
mod snapshot;
mod terminal;
mod timer;
mod types;
pub(crate) use kinds::{Counter, Measure};
pub use snapshot::snapshot;
use std::sync::atomic::{AtomicU64, Ordering};
pub(crate) use terminal::terminal;
pub(crate) use timer::Timer;
pub use types::{CounterSnapshot, LatencySnapshot, TelemetrySnapshot};
const BOUNDS: [u64; 13] = [
    1,
    5,
    10,
    25,
    50,
    100,
    250,
    500,
    1000,
    5000,
    30000,
    120000,
    u64::MAX,
];
static HISTOGRAMS: [histogram::Histogram; 10] = [const { histogram::Histogram::new() }; 10];
static COUNTERS: [AtomicU64; 9] = [const { AtomicU64::new(0) }; 9];
pub(crate) fn increment(counter: Counter) {
    add(&COUNTERS[counter as usize], 1);
}
pub(crate) fn duplicate<T>(value: T) -> T {
    increment(Counter::Duplicate);
    value
}
fn add(value: &AtomicU64, delta: u64) {
    let _ = value.fetch_update(Ordering::Relaxed, Ordering::Relaxed, |old| {
        Some(old.saturating_add(delta))
    });
}
