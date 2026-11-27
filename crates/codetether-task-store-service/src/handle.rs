//! Request dispatch with default-disabled, reader-first review negotiation.
use crate::{Reviewer, Store};
use anyhow::{Result, bail};
use codetether_goal_core::TaskLog;
use codetether_task_store_client::{Operation, Request, Response, ReviewCapabilities};

impl Store {
    /// Process a request in the authenticated caller's namespace.
    /// # Arguments
    /// `uid` comes from peer credentials, never JSON. `reviewer` decides completion.
    /// # Returns
    /// Ordered history, successful append acknowledgment, or disabled capabilities.
    /// # Errors
    /// Invalid input, storage failure, rejected completion, or disabled review calls.
    /// # Examples
    /// ```no_run
    /// # fn example(store: codetether_task_store_service::Store, reviewer: impl codetether_task_store_service::Reviewer) -> anyhow::Result<()> {
    /// use codetether_task_store_client::{Operation, Request, ReviewProtocol};
    /// let reply = store.handle(1000, Request { key: "/repo/tasks".into(),
    ///     action: Operation::Capabilities { protocol: ReviewProtocol::V2 } }, &reviewer)?;
    /// assert!(!reply.review.unwrap().supported);
    /// # Ok(()) }
    /// ```
    pub fn handle(&self, uid: u32, request: Request, reviewer: &impl Reviewer) -> Result<Response> {
        let log = TaskLog::local(self.path(uid, &request.key)?);
        match request.action {
            Operation::Read => Ok(Response {
                events: log
                    .read_all_blocking()?
                    .into_iter()
                    .map(serde_json::to_value)
                    .collect::<Result<_, _>>()?,
                ..Response::default()
            }),
            Operation::Append { event } => {
                crate::append::append(&log, serde_json::from_value(event)?, reviewer)
            }
            Operation::Capabilities { protocol } => Ok(Response {
                review: Some(ReviewCapabilities {
                    protocol,
                    supported: self.reviews.is_some(),
                }),
                ..Response::default()
            }),
            operation @ (Operation::ReviewSubmit { .. }
            | Operation::ReviewStatus { .. }
            | Operation::ReviewCancel { .. }) => {
                if let Some(owner) = &self.reviews {
                    return owner.handle(uid, &request.key, &log, operation);
                }
                bail!("TASK_REVIEW_UNSUPPORTED: protected asynchronous review is disabled")
            }
        }
    }
}
