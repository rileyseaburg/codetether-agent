//! Explicit legacy-success semantics over the durable v2 review protocol.
use crate::{Host, SessionTaskTool};
use std::time::Duration;

pub(crate) const DESCRIPTION: &str = "Manage work items, not the session goal. Done requires evidence in note and \
     an independent durable review. This compatibility tool waits for that same \
     review and reports success only for current verified task completion. A \
     wait timeout is NOT completion and does not cancel the review. Keep the \
     returned request/review identity; retries must use the runtime's original \
     submission descriptor. Other task actions retain their ordinary meaning. \
     Finishing tasks does not complete the session goal.";

impl<H: Host> SessionTaskTool<H> {
    /// Select legacy success semantics while waiting on one durable v2 job.
    ///
    /// The embedding must supply the same authority and retained submission
    /// scope required by [`Self::review_v2`]. The default tool is unchanged.
    /// # Arguments
    /// `wait` limits this caller's wait, not the owner's execution deadline.
    /// # Returns
    /// A tool that submits once and polls status without holding journal locks.
    /// Dropping the wait never cancels or restarts its durable review.
    /// # Errors
    /// Rejects zero waits and waits exceeding the 600-second caller cap.
    /// # Examples
    /// ```text
    /// let tool = SessionTaskTool::<App>::review_wait(Duration::from_secs(120))?;
    /// // Invoke inside the existing owner and with_review_submission scopes.
    /// ```
    pub fn review_wait(wait: Duration) -> anyhow::Result<Self> {
        anyhow::ensure!(
            !wait.is_zero() && wait <= Duration::from_secs(600),
            "REVIEW_WAIT_LIMIT_INVALID"
        );
        let mut tool = Self::review_v2();
        tool.review_wait = Some(wait);
        Ok(tool)
    }
}
