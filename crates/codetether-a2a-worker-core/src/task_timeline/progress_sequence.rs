//! Allocate monotonic heartbeat checkpoints shared by progress snapshots.
use super::TaskProgressState;
use std::sync::atomic::Ordering;

impl TaskProgressState {
    /// Allocate a checkpoint sequence for the next heartbeat snapshot.
    ///
    /// Clones share the counter. Clearing progress starts a new counter without
    /// changing snapshots retained by an earlier run.
    /// # Returns
    /// A positive PostgreSQL integer, or `None` when the counter is exhausted.
    /// # Examples
    /// ```
    /// use codetether_a2a_worker_core::task_timeline::TaskProgressState;
    /// let progress = TaskProgressState::default();
    /// assert_eq!(progress.next_heartbeat_sequence(), Some(1));
    /// assert_eq!(progress.clone().next_heartbeat_sequence(), Some(2));
    /// ```
    pub fn next_heartbeat_sequence(&self) -> Option<u32> {
        let mut value = self.heartbeat_sequence.load(Ordering::Relaxed);
        loop {
            if value >= i32::MAX as u32 {
                return None;
            }
            match self.heartbeat_sequence.compare_exchange_weak(
                value,
                value + 1,
                Ordering::Relaxed,
                Ordering::Relaxed,
            ) {
                Ok(_) => return Some(value + 1),
                Err(observed) => value = observed,
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sequence_stops_at_database_integer_limit() {
        let state = TaskProgressState::default();
        state
            .heartbeat_sequence
            .store(i32::MAX as u32 - 1, Ordering::Relaxed);
        assert_eq!(state.next_heartbeat_sequence(), Some(i32::MAX as u32));
        assert_eq!(state.clone().next_heartbeat_sequence(), None);
    }
}
