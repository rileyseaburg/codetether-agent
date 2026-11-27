//! Bind untrusted worker claims to service-owned identity and execution policy.
use crate::{ReviewControl, ReviewOwner};
use anyhow::{Context, Result, bail};
use codetether_goal_core::{
    TaskState,
    review::{ReviewRecord, ReviewRequest},
};
use codetether_task_store_client::Operation;
use sha2::{Digest, Sha256};

pub(super) fn session(uid: u32, key: &str) -> String {
    format!("uid-{uid}-journal-{:x}", Sha256::digest(key.as_bytes()))
}

pub(super) fn bind(
    owner: &ReviewOwner,
    state: &TaskState,
    operation: Operation,
    parent: Option<&ReviewControl>,
) -> Result<ReviewRequest> {
    let original = existing(state, &operation);
    let Operation::ReviewSubmit {
        request_id,
        task_id,
        expected_revision,
        evidence,
        ..
    } = operation
    else {
        bail!("REVIEW_SUBMISSION_REQUIRED")
    };
    // Changed claims or service policy still fail the exact admission match.
    let (session_id, deadline_ms) = if let Some(record) = original {
        (
            record.request.session_id.clone(),
            record.request.deadline_ms,
        )
    } else {
        let parent = parent.context("REVIEW_CONTROL_SOURCE_REQUIRED")?;
        let session = parent
            .control
            .session_id()
            .context("REVIEW_ATTACHED_CONTROL_REQUIRED")?;
        let limit = crate::review_control::now()?
            .checked_add(120_000)
            .context("review deadline overflow")?;
        (session.to_owned(), limit.min(parent.deadline_ms))
    };
    Ok(ReviewRequest {
        request_id,
        task_id,
        expected_revision,
        evidence,
        workspace: owner
            .workspace
            .to_str()
            .context("non-UTF8 review workspace")?
            .into(),
        policy: owner.policy.clone(),
        session_id,
        deadline_ms,
    })
}

pub(super) fn existing<'a>(
    state: &'a TaskState,
    operation: &Operation,
) -> Option<&'a ReviewRecord> {
    let Operation::ReviewSubmit { request_id, .. } = operation else {
        return None;
    };
    // The authenticated journal is the namespace, including after parent exit.
    state
        .reviews
        .values()
        .find(|record| record.request.request_id == *request_id)
}
