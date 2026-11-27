//! Strict review negotiation types; recognizing a version never enables it.
use serde::{Deserialize, Serialize};

/// Wire versions understood by this client; unknown versions fail parsing.
/// # Examples
/// ```
/// use codetether_task_store_client::ReviewProtocol;
/// match ReviewProtocol::V2 {
///     ReviewProtocol::V2 => assert_eq!(serde_json::to_value(ReviewProtocol::V2).unwrap(), "task-review-v2"),
/// }
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ReviewProtocol {
    /// Durable asynchronous review contract, subject to service capability.
    #[serde(rename = "task-review-v2")]
    V2,
}

/// Service capability, not an admission receipt or completed task.
/// # Examples
/// ```
/// use codetether_task_store_client::{ReviewCapabilities, ReviewProtocol};
/// let capability = ReviewCapabilities { protocol: ReviewProtocol::V2, supported: false };
/// assert!(!capability.supported);
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReviewCapabilities {
    /// Exact protocol whose support was queried.
    pub protocol: ReviewProtocol,
    /// True only when service and runtime can uphold the whole contract.
    pub supported: bool,
}
