//! Backwards-compatible replies for journal operations and review negotiation.
use crate::{ReviewCapabilities, ReviewResult};
use serde::{Deserialize, Serialize};

/// Reply containing authoritative events, capabilities, or a refusal.
/// Missing review metadata in an old reply never implies async support.
/// # Examples
/// ```
/// let response = codetether_task_store_client::Response::default();
/// assert!(response.error.is_none());
/// assert!(response.review.is_none());
/// ```
#[derive(Debug, Default, Serialize, Deserialize)]
pub struct Response {
    /// Ordered events; empty for a successful append.
    pub events: Vec<serde_json::Value>,
    /// A refusal or storage error; clients must not fall back to local storage.
    pub error: Option<String>,
    /// Present only for negotiation; omitted from legacy journal replies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub review: Option<ReviewCapabilities>,
    /// Durable review result; omitted from legacy and capability replies.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub review_result: Option<ReviewResult>,
}
