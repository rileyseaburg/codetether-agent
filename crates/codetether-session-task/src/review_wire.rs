//! Worker-claim-only wire requests; no workspace, policy, or reviewer fields.
use crate::params::Params;
use anyhow::{Context, Result, bail};
use codetether_task_store_client::{Operation, ReviewProtocol};

pub(super) fn request(p: &Params) -> Result<Operation> {
    let protocol = ReviewProtocol::V2;
    if p.action == "review_status" || p.action == "review_cancel" {
        let review_id = p
            .review_id
            .as_ref()
            .filter(|id| !id.trim().is_empty())
            .context("REVIEW_ID_REQUIRED")?
            .clone();
        return Ok(if p.action == "review_cancel" {
            Operation::ReviewCancel {
                protocol,
                review_id,
            }
        } else {
            Operation::ReviewStatus {
                protocol,
                review_id,
            }
        });
    }
    if p.action != "task_status" || p.status.as_deref() != Some("done") {
        bail!("REVIEW_OPERATION_REQUIRED");
    }
    let (Some(task_id), Some(request_id), Some(expected_revision), Some(evidence)) =
        (&p.id, &p.request_id, p.expected_revision, &p.note)
    else {
        bail!("REVIEW_INPUT_REQUIRED: id, request_id, expected_revision and note");
    };
    Ok(Operation::ReviewSubmit {
        protocol,
        task_id: task_id.clone(),
        request_id: request_id.clone(),
        expected_revision,
        evidence: evidence.clone(),
    })
}
