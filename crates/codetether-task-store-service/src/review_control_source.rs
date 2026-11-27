//! Trusted bridge from a protected journal namespace to its existing runtime.
use anyhow::Result;
use codetether_session_control::ControlHandle;

/// An existing parent execution and its non-renewable remaining allowance.
///
/// This capability is supplied by service configuration, never deserialized
/// from a worker request. The handle must retain the parent's durable gate.
/// # Examples
/// Construct `ReviewControl { control: existing_handle, deadline_ms, usage }` from
/// authenticated runtime state; do not allocate a standalone replacement.
pub struct ReviewControl {
    /// Attached parent control; its real session ID becomes the review owner.
    pub control: ControlHandle,
    /// Absolute UTC milliseconds, limited by the existing parent budget/deadline.
    /// Resolving the same execution again must not renew its allowance.
    pub deadline_ms: i64,
    /// Existing parent's durable idempotent accounting capability. It may not
    /// create a replacement goal, silently discard usage, or increase budgets.
    pub usage: std::sync::Arc<dyn codetether_session_control::usage::Recorder>,
}

/// Service-owned lookup of existing runtime capabilities, not a new executor.
///
/// The authenticated UID and journal namespace identify the authorization
/// target. Implementations must refuse unavailable or mismatched mappings,
/// preserve user pause/stop and budget gates, and retain execution identity.
/// They must not obtain credentials or create independent run leases.
/// # Implementors
/// A trusted embedding bridges its authenticated control plane here. The
/// default standalone service supplies none and cannot enable v2 execution.
#[async_trait::async_trait]
pub trait ReviewControlSource: Send + Sync + 'static {
    /// Resolve the already authorized parent for a protected journal.
    /// # Arguments
    /// `uid` is kernel-authenticated; `namespace` is the service-generated
    /// `uid-<uid>-journal-<sha256-key>` identity, also available during recovery.
    /// # Returns
    /// The existing attached control and its original remaining allowance.
    /// # Errors
    /// Refuse missing, ambiguous, expired or unauthorized runtime mappings.
    async fn resolve(&self, uid: u32, namespace: &str) -> Result<ReviewControl>;
}
