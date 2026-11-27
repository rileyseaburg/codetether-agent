//! Trusted runtime bindings for opt-in asynchronous review dispatch.
use codetether_review_coordinator::Coordinator;
use std::path::PathBuf;
/// Authority selected by the host, never deserialized from model arguments.
///
/// Hosts must retain the coordinator beyond a single tool call, authenticate
/// the journal/session association, and reduce deadlines to the parent budget.
/// This type does not enable v2 on existing hosts by itself.
/// # Examples
/// ```
/// let disabled: Option<codetether_session_task::ReviewContext> = None;
/// assert!(disabled.is_none());
/// ```
#[derive(Clone)]
pub struct ReviewContext {
    /// Runtime-owned scheduler, shared by calls within this authority.
    pub coordinator: Coordinator,
    /// Authenticated session namespace associated with the selected journal.
    pub session_id: String,
    /// Canonical authorized workspace, not a model-supplied path.
    pub workspace: PathBuf,
    /// Versioned independent-verifier policy selected by the runtime.
    pub policy: String,
    /// Absolute UTC milliseconds, fixed across retries and budget-bounded.
    pub deadline_ms: i64,
}

/// Review owner selected by an authenticated, v2-capable runtime.
/// Neither variant can be selected through model-supplied request metadata.
/// # Examples
/// Select `Protected` only for the authorized journal of a negotiated client;
/// the service is independently required to advertise protocol support.
pub enum ReviewAuthority {
    /// Local process-lifetime coordinator and its authenticated configuration.
    Native(ReviewContext),
    /// Configured protected service; all execution authority stays server-side.
    Protected,
}
