//! Capability-gated adapter; request data alone cannot opt a runtime into v2.
use crate::{Host, params::Params, review_response};
use codetether_goal_core::TaskLog;
use codetether_tool_core::ToolResult;
pub(crate) async fn run<H: Host>(log: &TaskLog, p: &Params) -> anyhow::Result<Option<ToolResult>> {
    let control = matches!(p.action.as_str(), "review_status" | "review_cancel");
    let completion = p.action == "task_status" && p.status.as_deref() == Some("done");
    if !control && !completion {
        return Ok(None);
    }
    if p.review_protocol.is_none() && !control {
        return Ok(None);
    }
    if p.review_protocol.as_deref() != Some("task-review-v2") {
        return Ok(Some(ToolResult::error(
            "REVIEW_PROTOCOL_REQUIRED: negotiate task-review-v2",
        )));
    }
    let Some(authority) = H::review_authority(log, p.ct_session_id.as_deref()).await? else {
        return Ok(Some(ToolResult::error(
            "REVIEW_PROTOCOL_UNAVAILABLE: host has not enabled task-review-v2",
        )));
    };
    let context = match authority {
        crate::ReviewAuthority::Protected => {
            anyhow::ensure!(log.is_remote(), "REVIEW_REMOTE_AUTHORITY_REQUIRED");
            return crate::review_remote::run(log, p).await.map(Some);
        }
        crate::ReviewAuthority::Native(context) => context,
    };
    anyhow::ensure!(!log.is_remote(), "REVIEW_REMOTE_AUTHORITY_REQUIRED");
    let owner = &context.coordinator;
    let record = if control {
        let Some(id) = p.review_id.as_deref().filter(|s| !s.trim().is_empty()) else {
            return Ok(Some(ToolResult::error("REVIEW_ID_REQUIRED")));
        };
        let record = owner.status(log, id).await?;
        anyhow::ensure!(
            record.request.session_id == context.session_id,
            "REVIEW_OWNER_MISMATCH"
        );
        if p.action == "review_cancel" {
            owner.cancel(log, id).await?
        } else {
            record
        }
    } else {
        owner
            .submit(log, crate::review_request::bind(p, &context)?)
            .await?
    };
    Ok(Some(review_response::result(log, &record, owner).await?))
}
