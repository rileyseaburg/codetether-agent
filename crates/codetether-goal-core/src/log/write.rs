//! Async journal writes delegate to the same serialized writer as sync callers.
use super::TaskLog;
use crate::TaskEvent;
use anyhow::Result;

impl TaskLog {
    /// Append and flush an event without blocking the async executor.
    /// # Errors
    /// Returns remote, lock, serialization or durable-write errors.
    pub async fn append(&self, event: &TaskEvent) -> Result<()> {
        let (log, event) = (self.clone(), event.clone());
        tokio::task::spawn_blocking(move || log.append_blocking(&event)).await?
    }
}
