//! Close admission and wait for every accepted output receipt before release.
use super::Delivery;
use anyhow::{Result, ensure};
use std::time::Duration;
impl Delivery {
    /// Close admission and await accepted requests within a bounded deadline.
    /// # Arguments
    /// * `timeout` - Maximum duration to wait for outstanding delivery.
    /// # Returns
    /// Unit only when every admitted request has succeeded.
    /// # Errors
    /// Any failed, panicked, cancelled or timed-out request prevents release.
    /// Failure is sticky; calling this again cannot turn failure into success.
    /// # Examples
    /// ```no_run
    /// # async fn example() -> anyhow::Result<()> {
    /// let delivery = codetether_a2a_worker_core::output_delivery::Delivery::default();
    /// delivery.drain(std::time::Duration::from_secs(30)).await?;
    /// # Ok(()) }
    /// ```
    pub async fn drain(&self, timeout: Duration) -> Result<()> {
        self.state
            .lock()
            .map_err(|_| anyhow::anyhow!("output barrier poisoned"))?
            .closed = true;
        let result = tokio::time::timeout(timeout, async {
            loop {
                let notified = self.changed.notified();
                tokio::pin!(notified);
                notified.as_mut().enable();
                {
                    let state = self
                        .state
                        .lock()
                        .map_err(|_| anyhow::anyhow!("output barrier poisoned"))?;
                    if state.pending == 0 {
                        ensure!(!state.failed, "output delivery failed; release withheld");
                        return Ok(());
                    }
                }
                notified.await;
            }
        })
        .await;
        match result {
            Ok(result) => result,
            Err(_) => {
                self.state
                    .lock()
                    .map_err(|_| anyhow::anyhow!("output barrier poisoned"))?
                    .failed = true;
                anyhow::bail!("output delivery timed out; release withheld")
            }
        }
    }
}
