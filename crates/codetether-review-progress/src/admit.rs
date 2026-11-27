//! Admit without eviction; terminal state occupies its slot until release.
use crate::{Id, ProgressError, ProgressEvent, ProgressHub, entry::Entry};
impl ProgressHub {
    /// Register a unique review and publish sequence one (Admitted).
    /// # Arguments
    /// `review_id` identifies this attempt; `task_id` identifies its saved task.
    /// # Returns
    /// The first snapshot, retained even without subscribers.
    /// # Errors
    /// Returns Exists or Full rather than resetting or evicting a review.
    /// # Examples
    /// ```
    /// use codetether_review_progress::{Id, ProgressHub};
    /// let hub = ProgressHub::new(1, 2).unwrap();
    /// let event = hub.admit(Id::new("r").unwrap(), Id::new("t").unwrap()).unwrap();
    /// assert_eq!(event.sequence, 1);
    /// ```
    pub fn admit(&self, review_id: Id, task_id: Id) -> Result<ProgressEvent, ProgressError> {
        let mut state = self.inner.lock();
        if state.entries.contains_key(&review_id) {
            return Err(ProgressError::Exists);
        }
        if state.entries.len() >= state.limit {
            return Err(ProgressError::Full);
        }
        let entry = Entry::new(review_id.clone(), task_id);
        let event = entry.event.clone();
        state.entries.insert(review_id, entry);
        let _ = self.sender.send(event.clone());
        Ok(event)
    }
}
