//! Account for delivery completion, including panic and task cancellation.
use super::Delivery;
use std::sync::Arc;
pub(super) struct Permit {
    pub(super) delivery: Arc<Delivery>,
    pub(super) successful: bool,
}
impl Permit {
    pub(super) fn complete(mut self, successful: bool) {
        self.successful = successful;
    }
}
impl Drop for Permit {
    fn drop(&mut self) {
        let mut state = self
            .delivery
            .state
            .lock()
            .unwrap_or_else(|e| e.into_inner());
        state.pending -= 1;
        state.failed |= !self.successful;
        drop(state);
        self.delivery.changed.notify_waiters();
    }
}
