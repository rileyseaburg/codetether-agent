//! Snapshot recovery and identifier-free timing reads.
use crate::{Id, ProgressEvent, ProgressHub, Timings};
use tokio::sync::broadcast;
impl ProgressHub {
    /// Subscribe to future global progress events without producer backpressure.
    /// On reconnect, subscribe FIRST, then call `latest` for each review; discard
    /// buffered events whose sequence is not newer than that snapshot. This
    /// avoids a read-then-subscribe race. Lag is reported by Tokio's receiver.
    pub fn subscribe(&self) -> broadcast::Receiver<ProgressEvent> {
        self.sender.subscribe()
    }
    /// Clone the retained latest snapshot, including terminal reviews.
    /// # Arguments
    /// `id` identifies an admitted review.
    /// # Returns
    /// None only for unknown or explicitly released reviews.
    pub fn latest(&self, id: &Id) -> Option<ProgressEvent> {
        self.inner
            .lock()
            .entries
            .get(id)
            .map(|entry| entry.event.clone())
    }
    /// Read fixed-cardinality timing totals at the latest publication.
    /// # Arguments
    /// `id` selects a review but is never embedded in the returned metrics.
    /// # Returns
    /// Eight cumulative timing buckets, or None for an unknown/released review.
    pub fn timings(&self, id: &Id) -> Option<Timings> {
        self.inner.lock().entries.get(id).map(|entry| entry.timings)
    }
}
