//! Private snapshot state and initial clock anchoring.
use crate::{Counts, Id, ProgressEvent, ReviewStage, Timings};
use std::time::{SystemTime, UNIX_EPOCH};
use tokio::time::Instant;

pub(crate) struct Entry {
    pub event: ProgressEvent,
    pub timings: Timings,
    pub started: Instant,
    pub stage_offset_ms: u64,
}
impl Entry {
    pub fn new(review_id: Id, task_id: Id) -> Self {
        let wall = millis(
            SystemTime::now()
                .duration_since(UNIX_EPOCH)
                .unwrap_or_default(),
        );
        Self {
            started: Instant::now(),
            stage_offset_ms: 0,
            timings: Timings::default(),
            event: ProgressEvent {
                review_id,
                task_id,
                sequence: 1,
                stage: ReviewStage::Admitted,
                started_at_ms: wall,
                stage_started_at_ms: wall,
                emitted_at_ms: wall,
                elapsed_ms: 0,
                stage_elapsed_ms: 0,
                heartbeat: false,
                tool: None,
                counts: Counts::default(),
            },
        }
    }
}
pub(crate) fn millis(duration: std::time::Duration) -> u64 {
    u64::try_from(duration.as_millis()).unwrap_or(u64::MAX)
}
