//! Durable projection of an admitted review and its fenced worker.
use super::{ReviewRequest, ReviewStatus};

/// One review job; transitions return a new value for journal persistence.
///
/// Obtain records through [`super::admit`] and [`super::transition`]. They do
/// not write storage or imply that an arbitrary caller is an authorized verifier.
/// # Examples
/// ```
/// use codetether_goal_core::{TaskState, review::ReviewRecord};
/// let state = TaskState::default();
/// let records: Vec<&ReviewRecord> = state.reviews.values().collect();
/// assert!(records.is_empty());
/// ```
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct ReviewRecord {
    /// Deterministic job identity derived from session and request identity.
    pub id: String,
    /// Immutable admitted request.
    pub request: ReviewRequest,
    /// SHA-256 of the complete canonical request descriptor.
    pub descriptor_digest: String,
    /// Current durable lifecycle state.
    pub status: ReviewStatus,
    /// Worker fencing generation; zero means never claimed.
    pub lease_generation: u64,
    /// Number of successful worker claims.
    pub attempt: u32,
    /// Admission time in UTC milliseconds.
    pub requested_at_ms: i64,
    /// Most recent transition time; persisted for replay-time deadline checks.
    #[serde(default)]
    pub updated_at_ms: i64,
    /// Independently bound input manifest, absent until binding.
    pub input_digest: Option<String>,
    /// Independent review report or terminal diagnostic.
    pub report: Option<String>,
    /// Trusted-runtime-selected verifier execution identity.
    pub verifier: Option<String>,
}
