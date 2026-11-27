//! Capture authority from the attached runtime, independently of model input.
use anyhow::{Context, Result, ensure};
use codetether_goal_core::TaskLog;
use codetether_session_control::ControlHandle;
use codetether_session_task::ReviewAuthority;
use std::path::PathBuf;

pub(crate) struct Binding {
    pub(crate) authority: ReviewAuthority,
    pub(crate) control: ControlHandle,
    pub(crate) session: String,
    pub(crate) path: PathBuf,
}

impl Binding {
    pub(crate) fn new(authority: ReviewAuthority) -> Result<Self> {
        let control = ControlHandle::current().context("REVIEW_CONTROL_REQUIRED")?;
        ensure!(!control.is_cancelled(), "REVIEW_PARENT_CANCELLED");
        let session = control
            .session_id()
            .context("REVIEW_SESSION_REQUIRED")?
            .to_owned();
        let path = codetether_native_goals::task_log_path(&session)?;
        let log = TaskLog::at(path.clone());
        match &authority {
            ReviewAuthority::Native(context) => {
                ensure!(!log.is_remote(), "REVIEW_REMOTE_AUTHORITY_REQUIRED");
                ensure!(context.session_id == session, "REVIEW_OWNER_MISMATCH");
                ensure!(
                    context.workspace.is_absolute()
                        && context.workspace.is_dir()
                        && context.workspace.canonicalize()? == context.workspace,
                    "REVIEW_WORKSPACE_MISMATCH"
                );
                ensure!(!context.policy.trim().is_empty(), "REVIEW_POLICY_REQUIRED");
            }
            ReviewAuthority::Protected => {
                ensure!(log.is_remote(), "REVIEW_REMOTE_AUTHORITY_REQUIRED");
            }
        }
        Ok(Self {
            authority,
            control,
            session,
            path,
        })
    }

    pub(crate) fn authority(&self) -> ReviewAuthority {
        match &self.authority {
            ReviewAuthority::Native(context) => ReviewAuthority::Native(context.clone()),
            ReviewAuthority::Protected => ReviewAuthority::Protected,
        }
    }
}
