//! Versioned review transport; no local coordinator or journal-write fallback.
use super::TaskLog;
use anyhow::{Context, Result, ensure};
use codetether_task_store_client::{Operation, ReviewProtocol, ReviewResult};

impl TaskLog {
    /// Forward an authorized review operation to this journal's service.
    ///
    /// The caller must establish runtime/client capability and session ownership
    /// before calling. Service negotiation is necessary, not authorization by
    /// itself. Existing local history still requires explicit migration.
    /// # Arguments
    /// `operation` must be a v2 submission, status query, or cancellation.
    /// # Returns
    /// A typed durable result; transport success does not imply task completion.
    /// # Errors
    /// Rejects local/invalid routes, unsupported services, missing replies,
    /// migration conflicts and transport failures. An interrupted submission
    /// has an unknown admission outcome: retry only with its original identity.
    /// # Examples
    /// Use the same request identifier after a timeout; never create a second
    /// review merely because an acknowledgment was lost.
    pub async fn remote_review(&self, operation: Operation) -> Result<ReviewResult> {
        ensure!(
            matches!(
                &operation,
                Operation::ReviewSubmit { .. }
                    | Operation::ReviewStatus { .. }
                    | Operation::ReviewCancel { .. }
            ),
            "REVIEW_OPERATION_REQUIRED"
        );
        let log = self.clone();
        tokio::task::spawn_blocking(move || {
            let capability = log
                .request(Operation::Capabilities {
                    protocol: ReviewProtocol::V2,
                })?
                .review
                .context("REVIEW_PROTOCOL_UNAVAILABLE: missing capability")?;
            ensure!(
                capability.protocol == ReviewProtocol::V2 && capability.supported,
                "REVIEW_PROTOCOL_UNAVAILABLE: service has not enabled task-review-v2"
            );
            if matches!(&operation, Operation::ReviewSubmit { .. }) {
                log.read_remote()?;
            }
            let result = log
                .request(operation)?
                .review_result
                .context("REVIEW_RESULT_MISSING")?;
            ensure!(
                result.protocol == ReviewProtocol::V2,
                "REVIEW_PROTOCOL_MISMATCH"
            );
            Ok(result)
        })
        .await?
    }
}
