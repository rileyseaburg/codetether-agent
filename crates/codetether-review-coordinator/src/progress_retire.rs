//! Aggregate observations exactly once, then free the transient registry slot.
use crate::Coordinator;
use codetether_review_progress::Id;
impl Coordinator {
    pub(crate) fn retire_progress(&self, id: &Id) {
        let Some(event) = self.0.progress.latest(id) else {
            return;
        };
        let Some(timing) = self.0.progress.timings(id) else {
            return;
        };
        if self.0.progress.release(id).is_ok() {
            crate::telemetry::terminal(&event, timing);
        }
    }
}

// Only a successful release records aggregate outcome counts. Repeated cleanup
// therefore cannot count the same retained observation twice. These aggregates
// survive subscriber loss, but are not durable receipts and reset on restart.
