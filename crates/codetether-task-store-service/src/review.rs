//! Completion review runs outside the requesting agent's process.
use anyhow::{Context, Result, ensure};
use codetether_goal_core::Task;
use std::path::PathBuf;

/// Independent completion decision using the stored requirement.
/// # Implementors
/// Production uses [`CommandReviewer`]; tests inject deterministic reviewers.
pub trait Reviewer {
    /// Return review evidence only on acceptance.
    /// # Errors
    /// Rejection, unavailability and malformed results must return an error.
    fn verify(&self, task: &Task, evidence: &str) -> Result<String>;
}
/// Administrator-selected reviewer with read-only filesystem confinement.
/// # Examples
/// ```no_run
/// let reviewer = codetether_task_store_service::review::CommandReviewer {
///     executable: "/usr/local/bin/codetether-task-review".into(),
///     workspace: "/srv/project".into(), store: "/var/lib/codetether-tasks".into(),
/// };
/// ```
pub struct CommandReviewer {
    /// Root-owned executable; never selected by request parameters.
    pub executable: PathBuf,
    /// Workspace selected by the service administrator.
    pub workspace: PathBuf,
    /// Private store hidden from verifier subprocesses.
    pub store: PathBuf,
}
impl Reviewer for CommandReviewer {
    fn verify(&self, task: &Task, evidence: &str) -> Result<String> {
        let request = serde_json::json!({"task": task, "evidence": evidence});
        let output = crate::review_process::run(self, &serde_json::to_vec(&request)?)?;
        ensure!(
            output.status.success(),
            "TASK_VERIFIER_UNAVAILABLE: reviewer failed"
        );
        let reply: serde_json::Value = serde_json::from_slice(&output.stdout)
            .context("TASK_VERIFIER_UNAVAILABLE: invalid reviewer response")?;
        ensure!(
            reply["accepted"] == true,
            "TASK_VERIFICATION_FAILED: {}",
            reply["report"]
        );
        let report = reply["report"]
            .as_str()
            .filter(|value| !value.trim().is_empty())
            .context("TASK_VERIFIER_UNAVAILABLE: missing report")?;
        Ok(report.into())
    }
}
