//! Install and resolve controls without manufacturing an independent lease.
use crate::{ReviewControl, ReviewControlSource, ReviewOwner};
use anyhow::{Context, Result, ensure};
use std::{
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

pub(super) fn now() -> Result<i64> {
    Ok(i64::try_from(
        SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis(),
    )?)
}

impl ReviewOwner {
    /// Bind the trusted parent-control lookup before attaching this owner.
    /// # Arguments
    /// `source` must resolve authenticated existing executions, not wire claims.
    /// # Returns
    /// This owner with control lookup installed; no jobs are started.
    /// # Errors
    /// Rejects replacement of an already configured source.
    /// # Examples
    /// ```text
    /// let owner = owner.with_controls(control_source)?;
    /// let store = Store::new(root).with_review_owner(owner)?;
    /// ```
    pub fn with_controls(mut self, source: Arc<dyn ReviewControlSource>) -> Result<Self> {
        ensure!(self.controls.is_none(), "REVIEW_CONTROL_SOURCE_ALREADY_SET");
        self.controls = Some(source);
        Ok(self)
    }

    pub(super) async fn parent(&self, uid: u32, namespace: &str) -> Result<ReviewControl> {
        let parent = self
            .controls
            .as_ref()
            .context("REVIEW_CONTROL_SOURCE_REQUIRED")?
            .resolve(uid, namespace)
            .await?;
        ensure!(
            parent.control.session_id().is_some(),
            "REVIEW_ATTACHED_CONTROL_REQUIRED"
        );
        ensure!(!parent.control.is_cancelled(), "REVIEW_PARENT_CANCELLED");
        ensure!(
            parent.deadline_ms > now()?,
            "REVIEW_PARENT_DEADLINE_EXPIRED"
        );
        Ok(parent)
    }
}
