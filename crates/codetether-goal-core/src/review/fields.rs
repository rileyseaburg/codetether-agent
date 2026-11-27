//! Validate and bind immutable evidence identities across worker updates.
use super::{ReviewRecord, ReviewStatus};
use anyhow::{Result, ensure};

pub(super) fn bind(old: &Option<String>, new: Option<String>) -> Result<Option<String>> {
    if let Some(value) = &new {
        ensure!(!value.trim().is_empty(), "REVIEW_EMPTY_FIELD");
        ensure!(
            old.as_ref().is_none_or(|old| old == value),
            "REVIEW_BINDING_CONFLICT"
        );
    }
    Ok(new.or_else(|| old.clone()))
}
pub(super) fn check(old: &ReviewRecord, next: &ReviewRecord) -> Result<()> {
    if let Some(report) = &next.report {
        ensure!(!report.trim().is_empty(), "REVIEW_EMPTY_REPORT");
    }
    if matches!(next.status, ReviewStatus::Finalizing | ReviewStatus::Passed) {
        ensure!(
            next.input_digest.as_deref().is_some_and(nonempty),
            "REVIEW_INPUT_REQUIRED"
        );
        ensure!(
            next.report.as_deref().is_some_and(nonempty),
            "REVIEW_REPORT_REQUIRED"
        );
        ensure!(
            next.verifier.as_deref().is_some_and(nonempty),
            "REVIEW_VERIFIER_REQUIRED"
        );
    }
    if next.status == ReviewStatus::Passed {
        ensure!(
            old.input_digest.as_deref().is_some_and(nonempty),
            "REVIEW_INPUT_NOT_BOUND"
        );
    }
    Ok(())
}
fn nonempty(value: &str) -> bool {
    !value.trim().is_empty()
}
