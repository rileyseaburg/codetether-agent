//! Explicit restart recovery within an administrator-selected UID namespace.
use crate::Store;
use anyhow::{Context, Result, ensure};
use codetether_goal_core::TaskLog;
use std::{ffi::OsStr, io::ErrorKind};

impl Store {
    /// Reconcile interrupted reviews and resume unclaimed work after restart.
    /// # Arguments
    /// `uid` must come from service configuration, not a request payload.
    /// # Returns
    /// Number of jobs reconciled or scheduled. Capacity-limited jobs remain
    /// durable; the service may call this again after capacity is released.
    /// # Errors
    /// Rejects absent ownership, symlinked storage, corrupt journals, and calls
    /// from an asynchronous runtime thread. No provider execution is retried
    /// when the earlier execution's outcome is unknown.
    /// # Examples
    /// Call `store.recover_reviews(authorized_uid)?` during service startup on
    /// its blocking thread, before accepting requests.
    pub fn recover_reviews(&self, uid: u32) -> Result<usize> {
        ensure!(
            tokio::runtime::Handle::try_current().is_err(),
            "review recovery requires a blocking service thread"
        );
        let owner = self.reviews.as_ref().context("TASK_REVIEW_UNSUPPORTED")?;
        let runtime = owner
            .runtime
            .as_ref()
            .context("review owner is shutting down")?;
        let location = self.path(uid, "/")?;
        let directory = location.parent().context("missing review namespace")?;
        match directory.symlink_metadata() {
            Ok(metadata) => ensure!(metadata.is_dir(), "invalid review namespace"),
            Err(error) if error.kind() == ErrorKind::NotFound => return Ok(0),
            Err(error) => return Err(error.into()),
        }
        let mut count = 0;
        for entry in directory.read_dir()? {
            let entry = entry?;
            let path = entry.path();
            if path.extension() != Some(OsStr::new("jsonl")) {
                continue;
            }
            ensure!(entry.file_type()?.is_file(), "invalid review journal entry");
            let name = path
                .file_stem()
                .and_then(OsStr::to_str)
                .context("invalid review journal name")?;
            ensure!(
                name.len() == 64
                    && name
                        .bytes()
                        .all(|byte| byte.is_ascii_digit() || (b'a'..=b'f').contains(&byte)),
                "invalid review journal name"
            );
            let namespace = format!("uid-{uid}-journal-{name}");
            count +=
                runtime.block_on(owner.recover_bound(uid, &namespace, &TaskLog::local(path)))?;
        }
        Ok(count)
    }
}
