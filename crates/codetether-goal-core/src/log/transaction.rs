//! Short serialized read/check/append transactions; never run external work here.
use super::TaskLog;
use crate::TaskEvent;
use anyhow::{Result, ensure};

impl TaskLog {
    /// Atomically inspect current local history and optionally append one event.
    ///
    /// The callback must not recurse into this journal or run model/network work.
    /// # Arguments
    /// * `operation` - Pure validation returning a result and optional durable event.
    /// # Returns
    /// The callback result after the event has been flushed.
    /// # Errors
    /// Rejects remote journals and returns lock, decoding, validation or write errors.
    /// # Examples
    /// ```no_run
    /// let log = codetether_goal_core::TaskLog::local("task.jsonl");
    /// let count = log.transaction_blocking(|events| Ok((events.len(), None))).unwrap();
    /// ```
    pub fn transaction_blocking<T>(
        &self,
        operation: impl FnOnce(&[TaskEvent]) -> Result<(T, Option<TaskEvent>)>,
    ) -> Result<T> {
        ensure!(
            !self.is_remote(),
            "remote journal transactions belong to the service"
        );
        let _lock = self.lock_local()?;
        let events = self.read_local_unlocked()?;
        let (value, event) = operation(&events)?;
        if let Some(event) = event {
            self.append_local_unlocked(&event)?;
        }
        Ok(value)
    }
}
