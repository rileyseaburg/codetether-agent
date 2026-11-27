//! Protected dispatch retains the service as sole source of review state.
use crate::{params::Params, review_wire};
use anyhow::Result;
use codetether_goal_core::TaskLog;
use codetether_tool_core::ToolResult;

pub(super) async fn run(log: &TaskLog, p: &Params) -> Result<ToolResult> {
    let request = review_wire::request(p)?;
    let result = log.remote_review(request).await?;
    // Reject mismatched receipts rather than presenting unrelated completion.
    if let Some(expected) = &p.review_id {
        anyhow::ensure!(result.review_id == *expected, "REVIEW_ID_MISMATCH");
    }
    if p.action == "task_status" {
        anyhow::ensure!(
            p.request_id.as_deref() == Some(result.request_id.as_str())
                && p.id.as_deref() == Some(result.task_id.as_str())
                && p.expected_revision == Some(result.reviewed_task_revision),
            "REVIEW_RECEIPT_MISMATCH"
        );
    }
    Ok(ToolResult::success(serde_json::to_string(&result)?))
}
