//! Drop-scoped ownership of one heartbeat driver.
use crate::hub::State;
use parking_lot::Mutex;
use std::sync::Weak;
use tokio::task::JoinHandle;

/// Runs one periodic heartbeat stream until dropped or its hub disappears.
/// Dropping stops the driver, but never releases snapshots or marks tasks done.
/// # Examples
/// ```
/// # tokio::runtime::Runtime::new().unwrap().block_on(async {
/// let hub = codetether_review_progress::ProgressHub::new(1, 8).unwrap();
/// let driver = hub.start_heartbeats(std::time::Duration::from_secs(5)).unwrap();
/// drop(driver);
/// # });
/// ```
pub struct Heartbeat {
    pub(crate) task: JoinHandle<()>,
    pub(crate) state: Weak<Mutex<State>>,
}
impl Drop for Heartbeat {
    fn drop(&mut self) {
        self.task.abort();
        if let Some(state) = self.state.upgrade() {
            state.lock().driver_active = false;
        }
    }
}
