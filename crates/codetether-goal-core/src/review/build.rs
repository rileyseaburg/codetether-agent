//! Build a transition while retaining immutable request and binding fields.
use super::{ReviewRecord, ReviewStatus, fields, lease};
use anyhow::{Result, ensure};

pub(super) fn record(
    old: &ReviewRecord,
    lease: u64,
    status: ReviewStatus,
    changes: (Option<String>, Option<String>, Option<String>),
    now: i64,
) -> Result<ReviewRecord> {
    let (input, report, verifier) = changes;
    let mut next = old.clone();
    next.status = status;
    next.updated_at_ms = now;
    lease::update(old, &mut next, lease)?;
    if status == ReviewStatus::Queued {
        ensure!(
            input.is_none() && report.is_none() && verifier.is_none(),
            "REVIEW_REQUEUE_FIELDS"
        );
        next.input_digest = None;
        next.report = None;
        next.verifier = None;
    } else {
        next.input_digest = fields::bind(&old.input_digest, input)?;
        next.verifier = fields::bind(&old.verifier, verifier)?;
        next.report = report.or_else(|| old.report.clone());
    }
    fields::check(old, &next)?;
    Ok(next)
}
