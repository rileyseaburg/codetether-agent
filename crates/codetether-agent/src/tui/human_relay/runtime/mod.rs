//! Session-scoped async runtime connecting `HumanRelayProvider` to the TUI.

mod ask;
mod frontend;
mod store;

use std::future::Future;

pub use ask::ask;
pub use frontend::{act, dismiss, pending, waiting};

tokio::task_local! {
    pub(super) static SESSION: String;
}

/// Bind a foreground turn future to a Human Relay session scope.
///
/// # Arguments
/// * `session` — Exact session identifier owned by the TUI.
/// * `future` — Turn future to execute.
///
/// # Returns
/// The wrapped future's output.
pub async fn scope<T>(session: String, future: impl Future<Output = T>) -> T {
    SESSION.scope(session, future).await
}

/// Bind both `codetether_question` and Human Relay scopes for a TUI prompt run.
pub async fn scope_with_question<T>(session: String, future: impl Future<Output = T>) -> T {
    codetether_question::runtime::scope(session.clone(), scope(session, future)).await
}

/// Whether the current task runs inside an attached TUI Human Relay scope.
pub fn available() -> bool {
    SESSION.try_with(|_| ()).is_ok()
}
