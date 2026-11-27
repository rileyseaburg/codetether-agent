//! Validated fixed capacity allocation for the progress hub.
use crate::{ProgressError, ProgressHub, hub::State};
use parking_lot::Mutex;
use std::{collections::HashMap, sync::Arc};
use tokio::sync::broadcast;
impl ProgressHub {
    /// Construct an emitter with bounded retained reviews and event backlog.
    /// # Arguments
    /// * `reviews` - Retained active plus terminal reviews, 1..=4096.
    /// * `events` - Broadcast backlog request, 1..=65536; Tokio rounds to a power of two.
    /// # Returns
    /// An empty in-memory emitter; no tasks or filesystem operations start.
    /// # Errors
    /// Returns invalid capacity for zero or excessive limits.
    /// # Examples
    /// ```
    /// assert!(codetether_review_progress::ProgressHub::new(8, 64).is_ok());
    /// ```
    pub fn new(reviews: usize, events: usize) -> Result<Self, ProgressError> {
        if !(1..=4096).contains(&reviews) || !(1..=65536).contains(&events) {
            return Err(ProgressError::InvalidCapacity);
        }
        let (sender, _) = broadcast::channel(events);
        Ok(Self {
            inner: Arc::new(Mutex::new(State {
                entries: HashMap::new(),
                limit: reviews,
                driver_active: false,
            })),
            sender,
        })
    }
}
