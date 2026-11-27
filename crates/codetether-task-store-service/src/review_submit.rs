//! Admit under the existing parent control; retries need no renewed allowance.
use crate::{ReviewOwner, review_request};
use anyhow::{Result, ensure};
use codetether_goal_core::{TaskLog, TaskState};
use codetether_task_store_client::Operation;

pub(super) async fn submit(
    owner: &ReviewOwner,
    log: &TaskLog,
    uid: u32,
    key: &str,
    operation: Operation,
) -> Result<String> {
    let namespace = review_request::session(uid, key);
    // Resolve outside the admission lock: control-plane I/O must not serialize
    // unrelated submissions. Re-read under the lock before assigning identity.
    let before = TaskState::from_log(&log.read_all().await?);
    ensure!(before.review_errors.is_empty(), "REVIEW_INVALID_JOURNAL");
    let parent = if review_request::existing(&before, &operation).is_some() {
        None
    } else {
        Some(owner.parent(uid, &namespace).await?)
    };
    let _admission = owner.admission.lock().await;
    let state = TaskState::from_log(&log.read_all().await?);
    ensure!(state.review_errors.is_empty(), "REVIEW_INVALID_JOURNAL");
    let request = review_request::bind(owner, &state, operation, parent.as_ref())?;
    let submission = owner.coordinator.submit(log, request);
    let record = match parent {
        Some(parent) => {
            codetether_session_control::usage::scope(
                Some(parent.usage),
                parent.control.scope(submission),
            )
            .await?
        }
        None => submission.await?,
    };
    Ok(record.id)
}
