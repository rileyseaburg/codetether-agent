//! Bounded caller waiting; durable execution remains owned by the coordinator.
use crate::{Host, params::Params, review_dispatch, review_wait_failure, review_wait_reply};
use anyhow::Result;
use codetether_goal_core::TaskLog;
use codetether_task_store_client::Completion;
use codetether_tool_core::ToolResult;
use std::time::Duration;

pub(super) async fn run<H: Host>(
    log: &TaskLog,
    mut p: Params,
    wait: Duration,
) -> Result<ToolResult> {
    let task = p.id.clone();
    let request = p.request_id.clone();
    let mut latest = None;
    let work = async {
        loop {
            let result = review_dispatch::run::<H>(log, &p)
                .await?
                .ok_or_else(|| anyhow::anyhow!("REVIEW_PROTOCOL_UNAVAILABLE"))?;
            let reply = review_wait_reply::decode(&result, &p, latest.as_ref())?;
            let pending = reply.completion == Completion::Pending;
            let complete = reply.completion == Completion::Complete;
            let delay = Duration::from_millis(reply.retry_after_ms.clamp(1_000, 10_000));
            p.action = "review_status".into();
            p.review_id = Some(reply.review_id.clone());
            latest = Some(reply);
            if !pending {
                return Ok::<ToolResult, anyhow::Error>(if complete {
                    ToolResult::success(result.output)
                } else {
                    ToolResult::error(result.output)
                });
            }
            tokio::time::sleep(delay).await;
        }
    };
    let (code, detail) = match tokio::time::timeout(wait, work).await {
        Ok(Ok(result)) => return Ok(result),
        Ok(Err(error)) => (
            "REVIEW_WAIT_UNAVAILABLE",
            Some(error.to_string().chars().take(4_096).collect::<String>()),
        ),
        Err(_) => ("REVIEW_WAIT_EXPIRED", None),
    };
    Ok(review_wait_failure::response(
        code,
        task.as_deref(),
        request.as_deref(),
        latest.as_ref(),
        detail,
    ))
}
