//! Receipt-aware observations stay separate from the authoritative fresh verdict.
use super::{CoverageReport, NodeVerdict};
use crate::Verdict;

/// A checked shadow report or a runtime/policy failure, with actual routing identity.
/// # Examples
/// Inspect `execution.verdict()` for comparison only; never commit it to a journal.
pub struct CoverageExecution {
    /// Strict coverage-validation result, not permission to complete a task.
    pub report: anyhow::Result<CoverageReport>,
    /// Provider/model identity captured by the execution harness.
    pub identity: String,
    /// Original response retained even when structured validation rejects it.
    pub raw: Option<String>,
}

impl CoverageExecution {
    /// Aggregate every checked obligation for advisory comparison and telemetry.
    /// An unavailable obligation prevents a pass; errors are not task rejections.
    /// # Examples
    /// `matches!(execution.verdict(), Verdict::Pass)` describes only this shadow.
    pub fn verdict(&self) -> Verdict {
        let report = match &self.report {
            Ok(report) => report,
            Err(error) => {
                return Verdict::Unavailable {
                    findings: error.to_string(),
                };
            }
        };
        if report.decisions.is_empty()
            || report
                .decisions
                .iter()
                .any(|node| node.verdict == NodeVerdict::Unavailable)
        {
            return Verdict::Unavailable {
                findings: "Receipt-aware coverage contains unverified obligations".into(),
            };
        }
        if report
            .decisions
            .iter()
            .any(|node| node.verdict == NodeVerdict::Fail)
        {
            return Verdict::Fail {
                findings: "Receipt-aware coverage contains rejected obligations".into(),
            };
        }
        Verdict::Pass
    }
}
