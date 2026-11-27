//! Cancellation-safe wall-time recording scoped to one operation future.
use super::{Measure, histogram};
use std::time::Instant;
pub(crate) struct Timer {
    measure: Measure,
    start: Instant,
}
impl Timer {
    pub(crate) fn start(measure: Measure) -> Self {
        Self {
            measure,
            start: Instant::now(),
        }
    }
}
impl Drop for Timer {
    fn drop(&mut self) {
        histogram::record(
            self.measure,
            u64::try_from(self.start.elapsed().as_millis()).unwrap_or(u64::MAX),
        );
    }
}
