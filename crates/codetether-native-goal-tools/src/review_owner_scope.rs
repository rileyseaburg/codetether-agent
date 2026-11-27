//! Scope entry and recovery must use the exact retained native execution owner.
use crate::ReviewOwner;
use anyhow::Result;
use codetether_goal_core::TaskLog;
use codetether_session_task::ReviewAuthority;
use std::future::Future;

impl ReviewOwner {
    /// Invoke a negotiated v2 client using this owner's retained authority.
    /// # Arguments
    /// `future` is caller work that has not yet been polled in this scope.
    /// # Returns
    /// The caller's output, with the previous authority restored on scope exit.
    /// # Errors
    /// Rejects missing, cancelled or different execution controls and changed
    /// journal routing before polling caller work. This does not renew deadlines.
    /// # Examples
    /// See [`ReviewOwner`] for an explicitly scoped invocation.
    pub async fn scope<T>(&self, future: impl Future<Output = T>) -> Result<T> {
        self.authorize()?;
        crate::review_authority::scope(
            Some(ReviewAuthority::Native(self.context.clone())), future,
        ).await
    }

    /// Reconcile durable jobs under the same authenticated execution binding.
    /// # Returns
    /// The number reconciled/scheduled; capacity-limited queued jobs remain durable.
    /// Interrupted provider executions become unavailable, never silently retried.
    /// # Errors
    /// Rejects a changed owner/routing or propagates journal and ownership failures.
    /// # Examples
    /// ```text
    /// // Called explicitly by the embedding runtime, within its control scope:
    /// let reconciled = owner.recover().await?;
    /// ```
    pub async fn recover(&self) -> Result<usize> {
        let log = self.authorize()?;
        self.context.coordinator.recover(&log).await
    }

    pub(super) fn authorize(&self) -> Result<TaskLog> {
        let log = TaskLog::at(self.binding.path.clone());
        self.binding.resolve(&log, Some(&self.binding.session))?;
        Ok(log)
    }
}