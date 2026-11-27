//! Trusted construction inputs, deliberately not deserializable from tool JSON.
use codetether_review_coordinator::{InputSource, Limits};
use std::{path::PathBuf, sync::Arc};

/// Runtime-selected configuration for a retained native review owner.
///
/// The runtime supplies immutable snapshot authority and a budget-bounded
/// absolute deadline. A worker cannot choose these values through tool input.
/// Neither this configuration nor its input source asserts dependency completeness.
/// # Examples
/// ```text
/// let options = ReviewOptions {
///     workspace, policy, inputs, limits, worker_model, deadline_ms,
/// };
/// ```
pub struct ReviewOptions {
    /// Authorized workspace; construction canonicalizes it.
    pub workspace: PathBuf,
    /// Versioned verifier policy, bound to every admitted job.
    pub policy: String,
    /// Trusted owner-retained immutable execution snapshots and input digests.
    pub inputs: Arc<dyn InputSource>,
    /// Operator-selected coordinator capacity; zero capacity remains disabled.
    pub limits: Limits,
    /// Actual worker routing used to select an independent verifier.
    pub worker_model: Option<String>,
    /// Absolute UTC milliseconds, already limited by the owning runtime budget.
    /// Scope entry and retries do not renew this deadline.
    pub deadline_ms: i64,
}
