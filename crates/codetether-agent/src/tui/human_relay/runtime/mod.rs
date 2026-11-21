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
/// Heap-allocate the prompt before constructing task-local wrappers. Prompt
/// futures are large; copying them through nested async scope frames can exceed
/// the default thread stack even before the first poll.
///
/// # Arguments
/// * `session` — Exact session identifier owned by the TUI.
/// * `future` — Turn future to execute.
///
/// # Returns
/// The wrapped future's output.
pub fn scope<T>(session: String, future: impl Future<Output = T>) -> impl Future<Output = T> {
    SESSION.scope(session, Box::pin(future))
}

/// Bind both `codetether_question` and Human Relay scopes for a TUI prompt run.
pub fn scope_with_question<T>(
    session: String,
    future: impl Future<Output = T>,
) -> impl Future<Output = T> {
    codetether_question::runtime::scope(session.clone(), scope(session, future))
}

/// Whether the current task runs inside an attached TUI Human Relay scope.
pub fn available() -> bool {
    SESSION.try_with(|_| ()).is_ok()
}
