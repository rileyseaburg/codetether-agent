//! Bind request content to authenticated host configuration, never model metadata.
use crate::{ReviewContext, params::Params};
use codetether_goal_core::review::ReviewRequest;
pub(crate) fn bind(p: &Params, context: &ReviewContext) -> anyhow::Result<ReviewRequest> {
    let (Some(id), Some(request_id), Some(expected_revision), Some(evidence)) =
        (&p.id, &p.request_id, p.expected_revision, &p.note)
    else {
        anyhow::bail!("REVIEW_INPUT_REQUIRED: id, request_id, expected_revision and note");
    };
    Ok(ReviewRequest {
        request_id: request_id.clone(),
        task_id: id.clone(),
        expected_revision,
        evidence: evidence.clone(),
        workspace: context.workspace.to_string_lossy().into_owned(),
        policy: context.policy.clone(),
        session_id: context.session_id.clone(),
        deadline_ms: context.deadline_ms,
    })
}
