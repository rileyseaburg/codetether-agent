//! Apply the tool's negotiated contract before journal dispatch.
use crate::params::Params;
use anyhow::{Context, Result, ensure};

pub(crate) fn bind(review_v2: bool, session: &str, params: &mut Params) -> Result<()> {
    let control = matches!(params.action.as_str(), "review_status" | "review_cancel");
    if !review_v2 {
        ensure!(
            params.review_protocol.is_none() && !control,
            "REVIEW_PROTOCOL_UNAVAILABLE: legacy tool has not negotiated task-review-v2"
        );
        return Ok(());
    }
    ensure!(
        params
            .review_protocol
            .as_deref()
            .is_none_or(|p| p == "task-review-v2"),
        "REVIEW_PROTOCOL_UNSUPPORTED"
    );
    params.review_protocol = Some("task-review-v2".into());
    if params.action == "task_status" && params.status.as_deref() == Some("done") {
        let submission =
            crate::submission_scope::current().context("REVIEW_SUBMISSION_CONTEXT_REQUIRED")?;
        ensure!(
            submission.session_id == session
                && params.id.as_deref() == Some(submission.task_id.as_str()),
            "REVIEW_SUBMISSION_OWNER_MISMATCH"
        );
        // Worker-supplied values cannot select another retry or revision.
        params.request_id = Some(submission.request_id);
        params.expected_revision = Some(submission.revision);
    }
    params.ct_session_id = Some(session.to_owned());
    Ok(())
}
