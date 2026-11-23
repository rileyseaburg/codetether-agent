//! Admit a bounded number of output requests before release closes admission.
use super::{Delivery, permit::Permit};
use anyhow::{Result, ensure};
use std::{future::Future, sync::Arc};
impl Delivery {
    /// Admit and spawn an output request before the release barrier closes.
    /// # Arguments
    /// * `request` - Future succeeding only after a durable output receipt.
    /// # Returns
    /// Unit when accepted. At most 64 requests may be pending per run.
    /// # Errors
    /// Rejects closed or full admission; overflow makes release fail closed.
    /// # Examples
    /// ```no_run
    /// # async fn example() -> anyhow::Result<()> {
    /// let delivery = std::sync::Arc::new(codetether_a2a_worker_core::output_delivery::Delivery::default());
    /// delivery.track(async { Ok(()) })?;
    /// # Ok(()) }
    /// ```
    pub fn track(
        self: &Arc<Self>,
        request: impl Future<Output = Result<()>> + Send + 'static,
    ) -> Result<()> {
        let mut state = self
            .state
            .lock()
            .map_err(|_| anyhow::anyhow!("output barrier poisoned"))?;
        ensure!(!state.closed, "output admission closed");
        if state.pending >= 64 {
            state.failed = true;
            anyhow::bail!("output delivery capacity exceeded");
        }
        state.pending += 1;
        let permit = Permit {
            delivery: Arc::clone(self),
            successful: false,
        };
        drop(state);
        tokio::spawn(async move {
            permit.complete(request.await.is_ok());
        });
        Ok(())
    }
}
