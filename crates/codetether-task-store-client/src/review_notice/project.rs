//! Consistency checks and finite-state presentation of durable review results.
use super::ReviewNotice;
use crate::{Completion, ReviewResult};

pub(super) fn project(reply: ReviewResult, success: bool) -> Option<ReviewNotice> {
    let active = matches!(
        reply.review_state.as_str(),
        "queued" | "running" | "finalizing"
    );
    let terminal = matches!(
        reply.review_state.as_str(),
        "passed" | "failed" | "unavailable" | "cancelled" | "stale"
    );
    let current_pass = reply.review_state == "passed"
        && reply.task_status.as_deref() == Some("done")
        && reply.reviewed_task_revision.checked_add(1) == Some(reply.task_revision);
    if !success
        || !(active || terminal)
        || (reply.completion == Completion::Complete) != current_pass
        || (reply.completion == Completion::Pending) != active
        || [&reply.review_id, &reply.task_id, &reply.request_id]
            .iter()
            .any(|id| id.trim().is_empty() || id.len() > 4096)
    {
        return None;
    }
    let id: String = reply
        .review_id
        .chars()
        .filter(|c| !c.is_control())
        .take(80)
        .collect();
    let state = reply.review_state.as_str();
    let summary = match reply.completion {
        Completion::Complete => format!("Task complete — review {id} passed"),
        Completion::Pending => format!("Review {id}: {state} — task not complete"),
        Completion::NotComplete => {
            format!("Review {id}: {state} — no current verified completion")
        }
    };
    Some(ReviewNotice {
        valid: true,
        completion: reply.completion,
        review_id: Some(reply.review_id),
        task_id: Some(reply.task_id),
        review_state: Some(reply.review_state),
        summary,
    })
}
