//! Versioned journal envelope for one complete review projection.
use super::ReviewRecord;
use serde::{Deserialize, Deserializer, de::Error};

/// The only supported task-review journal schema.
pub const REVIEW_SCHEMA_VERSION: u16 = 2;

/// One replayable review transition, optionally completing its task atomically.
///
/// Deserialization rejects unsupported versions before JSONL replay.
/// # Examples
/// ```no_run
/// # fn example(record: codetether_goal_core::review::ReviewRecord) {
/// use codetether_goal_core::{TaskEvent, review::ReviewEvent};
/// let event = TaskEvent::TaskReview(ReviewEvent::new(record));
/// assert!(serde_json::to_string(&event).unwrap().contains("task_review"));
/// # }
/// ```
#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, Deserialize)]
pub struct ReviewEvent {
    /// Envelope schema; unknown versions are rejected by the decoder and fold.
    #[serde(deserialize_with = "version")]
    pub schema_version: u16,
    /// Full immutable request and current transition state.
    pub record: ReviewRecord,
}
impl ReviewEvent {
    /// Wrap a transition using the supported schema version.
    pub fn new(record: ReviewRecord) -> Self {
        Self {
            schema_version: REVIEW_SCHEMA_VERSION,
            record,
        }
    }
}
fn version<'de, D: Deserializer<'de>>(deserializer: D) -> Result<u16, D::Error> {
    let version = u16::deserialize(deserializer)?;
    if version != REVIEW_SCHEMA_VERSION {
        return Err(D::Error::custom("unsupported task review schema version"));
    }
    Ok(version)
}
