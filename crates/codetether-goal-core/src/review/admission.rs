//! Pure admission validation and stable idempotent job construction.
use super::{ReviewRecord, ReviewRequest, ReviewStatus, identity};
use crate::TaskState;
use anyhow::{Result, ensure};

pub(super) fn run(state: &TaskState, request: &ReviewRequest, now: i64) -> Result<ReviewRecord> {
    let id = identity::id(request)?;
    let descriptor_digest = identity::descriptor(request)?;
    if let Some(existing) = state.reviews.get(&id) {
        ensure!(
            existing.request == *request && existing.descriptor_digest == descriptor_digest,
            "REVIEW_IDEMPOTENCY_CONFLICT"
        );
        return Ok(existing.clone());
    }
    super::admission_check::check(state, request, now)?;
    Ok(ReviewRecord {
        id,
        request: request.clone(),
        descriptor_digest,
        status: ReviewStatus::Queued,
        lease_generation: 0,
        attempt: 0,
        requested_at_ms: now,
        updated_at_ms: now,
        input_digest: None,
        report: None,
        verifier: None,
    })
}
