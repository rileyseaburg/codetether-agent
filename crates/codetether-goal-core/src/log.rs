//! Path-based append-only JSONL persistence, with no application dependency.

#[path = "log/locking.rs"]
mod locking;
#[path = "log/read.rs"]
mod read;
#[path = "log/remote.rs"]
mod remote;
#[path = "log/remote_review.rs"]
mod remote_review;
#[path = "log/transaction.rs"]
mod transaction;
#[path = "log/write.rs"]
mod write;
#[path = "log/write_blocking.rs"]
mod write_blocking;

use std::path::{Path, PathBuf};

/// Handle to a newline-terminated, append-only task event journal.
///
/// # Examples
/// ```
/// use codetether_goal_core::TaskLog;
/// let log = TaskLog::at("goal.tasks.jsonl");
/// assert_eq!(log.path(), std::path::Path::new("goal.tasks.jsonl"));
/// ```
#[derive(Clone)]
pub struct TaskLog {
    path: PathBuf,
    route: codetether_task_store_client::Route,
}

impl TaskLog {
    /// Open a journal at an explicit path; creation is deferred until append.
    ///
    /// # Examples
    /// ```
    /// use codetether_goal_core::TaskLog;
    /// assert_eq!(TaskLog::at("task.jsonl").path().to_str(), Some("task.jsonl"));
    /// ```
    pub fn at(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            route: codetether_task_store_client::Route::configured(),
        }
    }

    /// Construct service-owned local storage, bypassing client routing.
    /// Callers must never treat this local projection as protected storage.
    pub fn local(path: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            route: codetether_task_store_client::Route::Local,
        }
    }

    /// Connect a journal identity to an explicit protected service socket.
    /// # Arguments
    /// `path` is the original journal identity; `socket` selects its service.
    /// # Returns
    /// A remote handle that never falls back to local files.
    /// # Examples
    /// ```
    /// let log = codetether_goal_core::TaskLog::protected("/repo/task.jsonl", "/run/tasks/socket");
    /// assert!(log.is_remote());
    /// ```
    pub fn protected(path: impl Into<PathBuf>, socket: impl Into<PathBuf>) -> Self {
        Self {
            path: path.into(),
            route: codetether_task_store_client::Route::Socket(socket.into()),
        }
    }

    /// Whether this log requires the service, including invalid configuration.
    pub fn is_remote(&self) -> bool {
        !matches!(self.route, codetether_task_store_client::Route::Local)
    }

    /// Return the journal's storage path.
    ///
    /// # Examples
    /// ```
    /// use codetether_goal_core::TaskLog;
    /// assert!(TaskLog::at("task.jsonl").path().ends_with("task.jsonl"));
    /// ```
    pub fn path(&self) -> &Path {
        &self.path
    }
}
