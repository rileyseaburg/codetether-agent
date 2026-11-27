//! Explicit retirement after an authoritative store has accepted terminal state.
use crate::{Id, ProgressError, ProgressHub};
impl ProgressHub {
    /// Release a terminal snapshot after the caller's durable handoff.
    /// The hub cannot verify persistence; the caller must ensure the authoritative
    /// store and all interested consumers no longer depend on this entry. IDs
    /// must remain unique across attempts; do not reuse a released review ID.
    /// Already cloned snapshots remain valid after release.
    /// # Arguments
    /// `id` is the completed review being retired.
    /// # Returns
    /// Unit after removing the retained entry and freeing one registry slot.
    /// # Errors
    /// Returns Missing for an unknown review or Active for a nonterminal review.
    /// # Examples
    /// ```
    /// use codetether_review_progress::{Id, ProgressHub, ReviewStage, Update};
    /// let hub = ProgressHub::new(1, 2).unwrap();
    /// let id = Id::new("r").unwrap();
    /// hub.admit(id.clone(), Id::new("t").unwrap()).unwrap();
    /// hub.publish(&id, Update::stage(ReviewStage::Passed)).unwrap();
    /// hub.release(&id).unwrap(); // only after external durable handoff
    /// assert!(hub.latest(&id).is_none());
    /// ```
    pub fn release(&self, id: &Id) -> Result<(), ProgressError> {
        let mut state = self.inner.lock();
        let entry = state.entries.get(id).ok_or(ProgressError::Missing)?;
        if !entry.event.stage.is_terminal() {
            return Err(ProgressError::Active);
        }
        state.entries.remove(id);
        Ok(())
    }
}
