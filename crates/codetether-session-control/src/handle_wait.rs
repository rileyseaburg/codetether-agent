//! Preserve delegated work across typed human holds without retrying other errors.
use crate::{ControlHandle, ExecutionHold};

impl ControlHandle {
    /// Wait for transient or durable human pauses, retaining the current run.
    ///
    /// Callers must retain their existing outer deadline; this method does not
    /// extend it, acquire a new lease, grant permission, or alter a budget.
    ///
    /// # Returns
    /// Unit only after the original runtime gate permits the next step.
    ///
    /// # Errors
    /// Propagates cancellation, exhausted budgets, storage and policy errors.
    /// Only a typed [`ExecutionHold`] is retried.
    ///
    /// # Examples
    /// A delegated runner calls `handle.wait_ready().await?` before each step.
    pub async fn wait_ready(&self) -> anyhow::Result<()> {
        loop {
            match self.ready().await {
                Err(error) if error.is::<ExecutionHold>() => {
                    tokio::select! {
                        _ = self.cancelled() => anyhow::bail!("Session execution cancelled"),
                        _ = tokio::time::sleep(std::time::Duration::from_millis(250)) => {},
                    }
                }
                result => return result,
            }
        }
    }
}
