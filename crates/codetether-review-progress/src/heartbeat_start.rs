//! Bounded-cadence liveness without a strong reference cycle.
use crate::{Heartbeat, ProgressError, ProgressHub};
use std::{sync::Arc, time::Duration};
use tokio::time::{Instant, MissedTickBehavior};
impl ProgressHub {
    /// Start the sole automatic heartbeat driver for this hub.
    /// A healthy executor emits at `period`, which must not exceed five seconds.
    /// Missed ticks are skipped rather than replayed in an unbounded burst.
    /// # Arguments
    /// `period` is the positive cadence, at most five seconds.
    /// # Returns
    /// A drop guard; retain it while heartbeats are needed.
    /// # Errors
    /// Invalid interval, missing Tokio runtime, or an already-running driver.
    pub fn start_heartbeats(&self, period: Duration) -> Result<Heartbeat, ProgressError> {
        if period.is_zero() || period > Duration::from_secs(5) {
            return Err(ProgressError::InvalidInterval);
        }
        let runtime =
            tokio::runtime::Handle::try_current().map_err(|_| ProgressError::RuntimeUnavailable)?;
        let mut state = self.inner.lock();
        if state.driver_active {
            return Err(ProgressError::DriverRunning);
        }
        state.driver_active = true;
        let weak = Arc::downgrade(&self.inner);
        let handle_weak = weak.clone();
        let sender = self.sender.clone();
        let first = Instant::now() + period;
        let task = runtime.spawn(async move {
            let mut ticks = tokio::time::interval_at(first, period);
            ticks.set_missed_tick_behavior(MissedTickBehavior::Skip);
            loop {
                ticks.tick().await;
                let Some(inner) = weak.upgrade() else {
                    break;
                };
                let mut state = inner.lock();
                for entry in state.entries.values_mut() {
                    if let Ok(event) = entry.advance(None) {
                        let _ = sender.send(event);
                    }
                }
            }
        });
        Ok(Heartbeat {
            task,
            state: handle_weak,
        })
    }
}
