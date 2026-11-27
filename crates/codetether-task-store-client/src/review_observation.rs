//! Optional review telemetry; never a replacement for the durable result.
use codetether_review_progress::{ProgressEvent, Timings};
use serde::{Deserialize, Serialize};

/// Durable timing anchors and optional process-local progress observations.
/// Missing observations mean unavailable telemetry, not successful completion.
/// # Examples
/// `ReviewObservation::default()` represents a reply from an older v2 owner.
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct ReviewObservation {
    /// Original durable admission time, in Unix milliseconds.
    pub requested_at_ms: Option<i64>,
    /// Most recent durable transition time, in Unix milliseconds.
    pub updated_at_ms: Option<i64>,
    /// Original absolute deadline; polling never extends it.
    pub deadline_ms: Option<i64>,
    /// Latest redacted owner observation, if the execution is still retained.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub progress: Option<ProgressEvent>,
    /// Fixed-cardinality stage totals observed near the progress snapshot.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub timings: Option<Timings>,
}
