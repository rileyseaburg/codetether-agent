//! A bare PASS cannot authorize abandoning a goal.
use crate::{Verdict, VerificationRequest};
use codetether_goal_core::GoalStatus;

pub(super) fn parse(report: &str, request: &VerificationRequest) -> Verdict {
    let verdict = Verdict::parse(report);
    if request.claimed != GoalStatus::Blocked || !matches!(verdict, Verdict::Pass) {
        return verdict;
    }
    if !super::blocked_shape::valid(report, request.success_criteria.len().max(1)) {
        return reject(
            report,
            "Missing external evidence or full coverage, or report admits authorization wait/open work",
        );
    }
    Verdict::Pass
}

fn reject(report: &str, reason: &str) -> Verdict {
    Verdict::Fail {
        findings: format!(
            "BLOCKED_PROOF_INCOMPLETE: {reason}. Continue actionable work.\n\n{report}"
        ),
    }
}

#[cfg(test)]
#[path = "blocked_report_tests.rs"]
mod tests;
