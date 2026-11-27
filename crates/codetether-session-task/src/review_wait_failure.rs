//! Preserve retry identities without mistaking a caller timeout for job failure.
use codetether_task_store_client::ReviewResult;
use codetether_tool_core::ToolResult;

pub(super) fn response(
    code: &str,
    task: Option<&str>,
    request: Option<&str>,
    latest: Option<&ReviewResult>,
    detail: Option<String>,
) -> ToolResult {
    ToolResult::error(
        serde_json::json!({
            "code": code,
            "detail": detail,
            "task_id": task,
            "request_id": request,
            "review_id": latest.map(|reply| reply.review_id.as_str()),
            "completion": "not_complete",
            "last_observed": latest,
            "message": "Current completion was not established. The owner job was not \
                cancelled or restarted by this wait. Retry with the original runtime \
                submission descriptor; a missing review ID means admission may have \
                succeeded without an acknowledgement."
        })
        .to_string(),
    )
}
