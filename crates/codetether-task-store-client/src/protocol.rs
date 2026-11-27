//! Strict, bounded-operation protocol; no delete, replace or arbitrary path I/O.
use crate::ReviewProtocol;
use serde::{Deserialize, Serialize};

/// Journal operations and explicitly versioned review negotiation/control.
/// # Examples
/// ```
/// use codetether_task_store_client::Operation;
/// assert!(matches!(Operation::Read, Operation::Read));
/// ```
#[derive(Debug, Serialize, Deserialize)]
#[serde(tag = "operation", rename_all = "snake_case", deny_unknown_fields)]
pub enum Operation {
    /// Return the complete ordered event history.
    Read,
    /// Append a typed event after service-side validation and review.
    Append { event: serde_json::Value },
    /// Discover support without scheduling or mutating a journal.
    Capabilities {
        /// Wire version requested, not permission to activate it.
        protocol: ReviewProtocol,
    },
    /// Submit worker claims; the service supplies execution authority.
    ReviewSubmit {
        /// Explicitly negotiated wire version.
        protocol: ReviewProtocol,
        /// Stable identifier reused after an uncertain acknowledgment.
        request_id: String,
        /// Existing task within the authenticated journal namespace.
        task_id: String,
        /// Expected revision of the saved requirement.
        expected_revision: u64,
        /// Untrusted evidence for independent review, not an approval.
        evidence: String,
    },
    /// Read an existing review without starting another verifier.
    ReviewStatus {
        /// Explicitly negotiated wire version.
        protocol: ReviewProtocol,
        /// Existing review within the authenticated journal namespace.
        review_id: String,
    },
    /// Request cancellation, never rollback a committed result.
    ReviewCancel {
        /// Explicitly negotiated wire version.
        protocol: ReviewProtocol,
        /// Existing review within the authenticated journal namespace.
        review_id: String,
    },
}
/// One journal request. The key is an opaque identity, never a server file path.
/// # Examples
/// ```
/// use codetether_task_store_client::{Request, Operation};
/// let request = Request { key: "/repo/session.tasks.jsonl".into(), action: Operation::Read };
/// assert!(!request.key.is_empty());
/// ```
#[derive(Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Request {
    /// Absolute original journal identity, namespaced by authenticated peer UID.
    pub key: String,
    /// Requested operation; recognition does not imply async support.
    pub action: Operation,
}
