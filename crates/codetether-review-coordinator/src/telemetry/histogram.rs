//! Bounded atomic histograms; recording does not allocate or await consumers.
use super::{BOUNDS, HISTOGRAMS, LatencySnapshot, Measure, add};
use std::sync::atomic::{AtomicU64, Ordering};
pub(super) struct Histogram {
    samples: AtomicU64,
    sum_ms: AtomicU64,
    buckets: [AtomicU64; 13],
}
impl Histogram {
    pub(super) const fn new() -> Self {
        Self {
            samples: AtomicU64::new(0),
            sum_ms: AtomicU64::new(0),
            buckets: [const { AtomicU64::new(0) }; 13],
        }
    }
    pub(super) fn snapshot(&self, operation: &'static str) -> LatencySnapshot {
        let mut total = 0_u64;
        let buckets = std::array::from_fn(|index| {
            total = total.saturating_add(self.buckets[index].load(Ordering::Relaxed));
            total
        });
        LatencySnapshot {
            operation,
            buckets,
            samples: self.samples.load(Ordering::Relaxed),
            sum_ms: self.sum_ms.load(Ordering::Relaxed),
        }
    }
}
pub(super) fn record(measure: Measure, millis: u64) {
    let histogram = &HISTOGRAMS[measure as usize];
    for (index, bound) in BOUNDS.iter().enumerate() {
        if millis <= *bound {
            add(&histogram.buckets[index], 1);
            break;
        }
    }
    add(&histogram.sum_ms, millis);
    add(&histogram.samples, 1);
}
