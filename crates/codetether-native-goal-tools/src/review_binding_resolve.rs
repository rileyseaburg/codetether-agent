//! Recheck the owning invocation before exposing its coordinator capability.
use crate::review_binding::Binding;
use anyhow::{Context, Result, ensure};
use codetether_goal_core::TaskLog;
use codetether_session_control::ControlHandle;
use codetether_session_task::ReviewAuthority;

impl Binding {
    pub(crate) fn resolve(&self, log: &TaskLog, session: Option<&str>) -> Result<ReviewAuthority> {
        let current = ControlHandle::current().context("REVIEW_CONTROL_REQUIRED")?;
        ensure!(
            !self.control.is_cancelled() && !current.is_cancelled(),
            "REVIEW_PARENT_CANCELLED"
        );
        ensure!(
            current.same_execution(&self.control)
                && current.session_id() == Some(self.session.as_str())
                && session == Some(self.session.as_str())
                && log.path() == self.path.as_path(),
            "REVIEW_OWNER_MISMATCH"
        );
        let protected = matches!(&self.authority, ReviewAuthority::Protected);
        ensure!(
            log.is_remote() == protected,
            "REVIEW_REMOTE_AUTHORITY_REQUIRED"
        );
        ensure!(
            TaskLog::at(self.path.clone()).is_remote() == protected,
            "REVIEW_REMOTE_AUTHORITY_REQUIRED"
        );
        Ok(self.authority())
    }
}
