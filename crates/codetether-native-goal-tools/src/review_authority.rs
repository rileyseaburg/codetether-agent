//! Explicit review authority for a negotiated native client invocation.
//!
//! [`scope`] binds a trusted runtime's owner to its attached session control.
//! Tool JSON cannot install this binding. Existing callers remain disabled;
//! embedding runtimes must negotiate v2 and retain their coordinator separately.
use crate::review_binding::Binding;
use codetether_session_task::ReviewAuthority;
use std::future::Future;

tokio::task_local! { static CURRENT: Option<Binding>; }

/// Run one negotiated invocation with its runtime-selected review authority.
///
/// # Arguments
/// `authority` comes from the embedding runtime, never tool arguments. `None`
/// deliberately masks an outer binding. `future` is the invocation to poll.
/// # Returns
/// The invocation's output, restoring any outer binding on return or drop.
/// Spawned tasks do not inherit this scope; owner lifetime is managed separately.
/// # Errors
/// Rejects missing/standalone/cancelled session controls, invalid workspace
/// bindings, and native/protected storage mismatches before polling the work.
/// # Examples
/// ```text
/// Within the owning session's control scope, after negotiating task-review-v2:
/// review_authority::scope(Some(runtime_selected_authority), invoke_tool()).await
/// ```
pub async fn scope<T>(
    authority: Option<ReviewAuthority>,
    future: impl Future<Output = T>,
) -> anyhow::Result<T> {
    let binding = authority.map(Binding::new).transpose()?;
    Ok(CURRENT.scope(binding, future).await)
}

pub(crate) fn resolve(
    log: &codetether_goal_core::TaskLog,
    session_id: Option<&str>,
) -> anyhow::Result<Option<ReviewAuthority>> {
    CURRENT
        .try_with(|binding| {
            binding
                .as_ref()
                .map(|binding| binding.resolve(log, session_id))
                .transpose()
        })
        .unwrap_or(Ok(None))
}
