//! Private-process control requests without allocating another execution lease.
//!
//! A trusted helper owns the receiver from [`ExecutionProxy::channel`], forwards
//! requests to its parent, and acknowledges only the parent's response.
use anyhow::{Context, Result};
use tokio::sync::{mpsc, oneshot};

/// A finite request to the owning execution; carries no selectable identity.
/// # Examples
/// Match `Ready` to the parent's gate and `Usage(tokens)` to durable accounting.
#[derive(Debug, Clone, Copy)]
pub enum ProxyOperation {
    /// Wait until the existing parent permits another provider or tool step.
    Ready,
    /// Account for observed response tokens before returning that response.
    Usage(usize),
}

/// One request and its single-use acknowledgment channel.
/// # Examples
/// The transport forwards `operation`, then sends the result through `reply`.
pub struct ProxyRequest {
    /// Gate or usage operation; never a worker-supplied session or budget.
    pub operation: ProxyOperation,
    /// Return success only after the parent has accepted this operation.
    pub reply: oneshot::Sender<Result<()>>,
}

/// Cloneable bounded route to an inherited parent, not a standalone authority.
/// # Examples
/// Construct with `ExecutionProxy::channel()` and install with `proxy::scope`.
#[derive(Clone)]
pub struct ExecutionProxy(mpsc::Sender<ProxyRequest>);

impl ExecutionProxy {
    /// Create a route with at most eight waiting requests.
    /// # Returns
    /// The scoped handle and the transport's unique request receiver.
    pub fn channel() -> (Self, mpsc::Receiver<ProxyRequest>) {
        let (sender, receiver) = mpsc::channel(8);
        (Self(sender), receiver)
    }

    pub(crate) async fn request(&self, operation: ProxyOperation) -> Result<()> {
        let (reply, response) = oneshot::channel();
        self.0
            .send(ProxyRequest { operation, reply })
            .await
            .map_err(|_| anyhow::anyhow!("REVIEW_PARENT_CHANNEL_CLOSED"))?;
        response.await.context("REVIEW_PARENT_ACK_MISSING")?
    }
}

// Scope lifetime is owned by the helper transport. Closing its receiver makes
// retained handles fail closed; a handle cannot recreate its parent channel.
