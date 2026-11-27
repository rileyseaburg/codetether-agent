//! Validate trusted protocol responses before applying legacy success semantics.
use crate::params::Params;
use anyhow::{Result, ensure};
use codetether_task_store_client::{ReviewNotice, ReviewResult};
use codetether_tool_core::ToolResult;

pub(super) fn decode(
    result: &ToolResult,
    p: &Params,
    previous: Option<&ReviewResult>,
) -> Result<ReviewResult> {
    ensure!(
        result.success,
        "REVIEW_WAIT_QUERY_FAILED: {}",
        result.output.chars().take(2_048).collect::<String>()
    );
    ensure!(
        ReviewNotice::from_tool_output("session_task", &result.output, result.success)
            .is_some_and(|notice| notice.valid),
        "REVIEW_WAIT_REPLY_INVALID"
    );
    let reply: ReviewResult = serde_json::from_str(&result.output)?;
    ensure!(
        p.id.as_deref() == Some(reply.task_id.as_str())
            && p.request_id.as_deref() == Some(reply.request_id.as_str())
            && p.expected_revision == Some(reply.reviewed_task_revision),
        "REVIEW_WAIT_RECEIPT_MISMATCH"
    );
    if let Some(previous) = previous {
        ensure!(
            reply.review_id == previous.review_id
                && reply.request_id == previous.request_id
                && reply.task_id == previous.task_id
                && reply.reviewed_task_revision == previous.reviewed_task_revision,
            "REVIEW_WAIT_JOB_CHANGED"
        );
    }
    Ok(reply)
}

// Live telemetry never participates in any completion decision above.
