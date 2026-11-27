//! Trusted parent usage accounting retained across explicitly spawned reviews.
//!
//! A [`Recorder`] is supplied by the owning runtime. It must durably deduplicate
//! execution/sequence pairs; a helper cannot choose the parent or renew budgets.
use crate::GateFuture;
use std::{future::Future, sync::Arc};
tokio::task_local! { static RECORDER: Option<Arc<dyn Recorder>>; }

/// Durable accounting capability bound to an existing parent execution.
/// # Implementors
/// Record the charge and deduplication key atomically. Repeated identical keys
/// must not charge twice; conflicting token values must fail. Preserve usage
/// even after pause/stop. Never retry a provider to recover uncertain billing.
pub trait Recorder: Send + Sync + 'static {
    /// Acknowledge an observed charge only after durable idempotent recording.
    /// # Arguments
    /// `execution` is assigned by the owner from review/lease identity;
    /// `sequence` is its transport counter; `tokens` is observed provider usage.
    /// # Returns
    /// Unit after durable acceptance or an identical previously recorded charge.
    /// # Errors
    /// Return storage, authority, or conflicting-key errors, not success.
    fn record<'a>(&'a self, execution: &'a str, sequence: u64, tokens: usize) -> GateFuture<'a>;
}

/// Poll work with an already authorized recorder, restoring the previous one.
/// # Arguments
/// `recorder` is an owner capability; explicit `None` masks an outer scope.
/// # Returns
/// The delegated future's unchanged result.
/// # Examples
/// Install alongside the existing control before scheduling owned reviews.
pub async fn scope<T>(recorder: Option<Arc<dyn Recorder>>, future: impl Future<Output = T>) -> T {
    RECORDER.scope(recorder, future).await
}

/// Capture the current recorder for explicit propagation, never global lookup.
/// # Returns
/// The owner-bound recorder, or `None` when none was installed.
/// # Examples
/// A protected runner requires `current()` before it starts a helper process.
pub fn current() -> Option<Arc<dyn Recorder>> {
    RECORDER.try_with(Clone::clone).ok().flatten()
}
