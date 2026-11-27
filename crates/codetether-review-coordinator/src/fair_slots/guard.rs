//! Dropped waiters and granted slots always release their scheduler resources.
use super::Inner;
use std::sync::Arc;
pub(crate) struct Permit(pub(super) Arc<Inner>);
pub(super) struct Ticket {
    pub(super) owner: Arc<Inner>,
    pub(super) id: u64,
    pub(super) granted: bool,
}
impl Drop for Ticket {
    fn drop(&mut self) {
        if self.granted {
            return;
        }
        self.owner
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .remove(self.id);
        self.owner.changed.notify_waiters();
    }
}
impl Drop for Permit {
    fn drop(&mut self) {
        self.0
            .state
            .lock()
            .unwrap_or_else(std::sync::PoisonError::into_inner)
            .available += 1;
        self.0.changed.notify_waiters();
    }
}
