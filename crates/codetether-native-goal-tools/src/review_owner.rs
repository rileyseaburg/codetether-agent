//! Retained native execution authority shared by negotiated tool invocations.
use crate::review_binding::Binding;
use codetether_session_task::ReviewContext;

/// Native coordinator bound to one authenticated execution and local journal.
/// Retain this owner for the execution, rather than reconstructing it per call.
///
/// Construction does not advertise capability or begin verification. The
/// embedding runtime must explicitly negotiate v2 before entering [`Self::scope`].
/// Existing callers without a scope retain their legacy/disabled behavior.
/// # Examples
/// ```text
/// let owner = ReviewOwner::new::<ApplicationVerifier>(trusted_options)?;
/// let reply = owner.scope(invoke_negotiated_tool()).await?;
/// ```
pub struct ReviewOwner {
    pub(super) context: ReviewContext,
    pub(super) binding: Binding,
}
