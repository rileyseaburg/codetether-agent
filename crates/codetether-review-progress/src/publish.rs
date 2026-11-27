//! Nonblocking fanout with atomic latest-snapshot replacement.
use crate::{Id, ProgressError, ProgressEvent, ProgressHub, Update};
impl ProgressHub {
    /// Publish a stage and counters without waiting for receivers.
    /// # Arguments
    /// `id` identifies the admitted review; `update` carries only safe metadata.
    /// # Returns
    /// The retained, sequenced snapshot. Lagging receivers query `latest`.
    /// # Errors
    /// Rejects unknown/terminal reviews or exhausted sequences, without mutation.
    /// # Examples
    /// ```
    /// use codetether_review_progress::{Id, ProgressHub, ReviewStage, Update};
    /// let hub = ProgressHub::new(1, 2).unwrap();
    /// let id = Id::new("r").unwrap();
    /// hub.admit(id.clone(), Id::new("t").unwrap()).unwrap();
    /// assert_eq!(hub.publish(&id, Update::stage(ReviewStage::Queued)).unwrap().sequence, 2);
    /// ```
    pub fn publish(&self, id: &Id, update: Update) -> Result<ProgressEvent, ProgressError> {
        self.emit(id, Some(update))
    }
    /// Emit liveness without altering stage, counters, or stage-start time.
    /// # Arguments
    /// `id` identifies an admitted active review.
    /// # Returns
    /// A new sequence snapshot tagged as a heartbeat.
    /// # Errors
    /// Rejects unknown/terminal reviews or exhausted sequences.
    pub fn heartbeat(&self, id: &Id) -> Result<ProgressEvent, ProgressError> {
        self.emit(id, None)
    }
    fn emit(&self, id: &Id, update: Option<Update>) -> Result<ProgressEvent, ProgressError> {
        let mut state = self.inner.lock();
        let entry = state.entries.get_mut(id).ok_or(ProgressError::Missing)?;
        let event = entry.advance(update)?;
        let _ = self.sender.send(event.clone());
        Ok(event)
    }
}
