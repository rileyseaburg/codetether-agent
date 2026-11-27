//! Historical verdicts are labeled, never asserted to be the current cause.
use codetether_goal_core::Goal;
use codetether_goal_verification::VerdictRecord;

pub(super) fn text(goal: &Goal, records: &[VerdictRecord]) -> String {
    let mut out = String::from("\nRecorded verification history (newest first):\n");
    let mut found = false;
    for record in records.iter().rev().filter(|r| r.goal_id == goal.id) {
        found = true;
        out.push_str(&format!(
            "\n{} | claimed: {} | verifier: {}\nResult: {} | reviewed revision: {:?}\n",
            record.at,
            record.claimed,
            record.verifier,
            if record.unavailable {
                "unavailable"
            } else if record.escalated {
                "escalated"
            } else if record.passed {
                "PASS"
            } else {
                "FAIL"
            },
            record.goal_updated_at
        ));
        out.push_str("Submitted evidence (worker claim):\n");
        out.push_str(
            record
                .evidence
                .as_deref()
                .unwrap_or("Not retained in this historical record."),
        );
        out.push_str("\nVerifier findings:\n");
        out.push_str(
            record
                .findings
                .as_deref()
                .unwrap_or("No detailed findings retained."),
        );
        out.push('\n');
    }
    if !found {
        out.push_str(
            "No verification record for this goal. The original blocker reason is unavailable.\n",
        );
    }
    out.push_str("\nHistory may precede edits or status changes; it is not proof of a current blocker.\nResume retains budgets and review holds. Mark complete records a human override, not verifier proof.\n");
    out
}
