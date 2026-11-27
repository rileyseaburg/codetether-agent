//! Invocation-local private-process control; absent scopes preserve native paths.
//!
//! [`scope`] installs a trusted transport route. Explicit `None` masks outer
//! routes. Only explicit control-aware spawning propagates this capability.
use crate::execution_proxy::{ExecutionProxy, ProxyOperation};
use std::future::Future;
tokio::task_local! { static PROXY: Option<ExecutionProxy>; }

/// Run a future with the selected parent transport, restoring its predecessor.
/// # Arguments
/// `proxy` comes from trusted helper setup; `future` is the delegated work.
/// # Returns
/// The future's unchanged output; no execution lease is created.
/// # Examples
/// Use `scope(Some(proxy), review).await` inside the private helper only.
pub async fn scope<T>(proxy: Option<ExecutionProxy>, future: impl Future<Output = T>) -> T {
    PROXY.scope(proxy, future).await
}

/// Obtain the explicit route for propagation through trusted runtime spawning.
/// # Returns
/// `None` outside a scope or in an explicitly masked scope.
/// # Examples
/// `current()` is captured before spawning, not looked up in the new task.
pub fn current() -> Option<ExecutionProxy> {
    PROXY.try_with(Clone::clone).ok().flatten()
}

/// Check the inherited parent when present; otherwise preserve native gating.
/// # Returns
/// Unit after acknowledgment, or immediately when no proxy is installed.
/// # Errors
/// Returns transport closure, missing acknowledgment, or parent refusal.
/// # Examples
/// Existing provider/tool boundaries call `ready().await?` before execution.
pub async fn ready() -> anyhow::Result<()> {
    if let Some(proxy) = current() {
        proxy.request(ProxyOperation::Ready).await?;
    }
    Ok(())
}

/// Report observed tokens; return whether parent accounting handled the charge.
/// # Arguments
/// `tokens` is measured response usage, never a model-selected budget.
/// # Returns
/// `true` after parent acknowledgment; `false` preserves native accounting.
/// # Errors
/// Returns transport or durable accounting failures without retrying execution.
/// # Examples
/// Skip local accounting only when this function returns `Ok(true)`.
pub async fn record(tokens: usize) -> anyhow::Result<bool> {
    let Some(proxy) = current() else {
        return Ok(false);
    };
    proxy.request(ProxyOperation::Usage(tokens)).await?;
    Ok(true)
}
