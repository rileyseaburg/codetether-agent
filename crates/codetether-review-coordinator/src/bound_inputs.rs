//! Apply owner-selected workspace and policy checks before input acquisition.
use crate::{InputSource, ReviewInputs};
use anyhow::{Result, ensure};
use codetether_goal_core::review::ReviewRecord;
use std::{path::PathBuf, sync::Arc};

/// An input source restricted to one administrator/runtime-selected authority.
/// # Examples
/// ```text
/// let inputs = BoundInputs::new(workspace, policy, owner_input_source)?;
/// ```
pub struct BoundInputs {
    workspace: PathBuf,
    policy: String,
    source: Arc<dyn InputSource>,
}
impl BoundInputs {
    /// Bind a trusted input source without enabling review execution.
    /// # Arguments
    /// All parameters come from the runtime owner, not a submission payload.
    /// # Returns
    /// A canonical-workspace and exact-policy guard around `source`.
    /// # Errors
    /// Rejects missing directories and empty or oversized policy identities.
    /// # Examples
    /// ```text
    /// let bound = BoundInputs::new(workspace, "policy-v2".into(), source)?;
    /// ```
    pub fn new(workspace: PathBuf, policy: String, source: Arc<dyn InputSource>) -> Result<Self> {
        ensure!(
            !policy.trim().is_empty() && policy.len() <= 1024,
            "REVIEW_POLICY_REQUIRED"
        );
        let workspace = workspace.canonicalize()?;
        ensure!(workspace.is_dir(), "REVIEW_WORKSPACE_MISMATCH");
        Ok(Self {
            workspace,
            policy,
            source,
        })
    }

    /// Recheck authority and obtain the current independently captured inputs.
    /// # Errors
    /// Rejects changed authority, capture failures and noncanonical snapshots.
    pub async fn capture(&self, job: &ReviewRecord) -> Result<ReviewInputs> {
        ensure!(
            std::path::Path::new(&job.request.workspace) == self.workspace
                && job.request.policy == self.policy,
            "REVIEW_INPUT_AUTHORITY_MISMATCH"
        );
        let inputs = self.source.capture(job).await?;
        ensure!(
            inputs.workspace.is_absolute()
                && inputs.workspace.is_dir()
                && inputs.workspace.canonicalize()? == inputs.workspace,
            "REVIEW_SNAPSHOT_UNAVAILABLE"
        );
        Ok(inputs)
    }

    /// Obtain execution inputs only if they still match the durable input fence.
    /// # Errors
    /// Rejects absent or changed bindings before a verifier can be created.
    pub async fn execution(&self, job: &ReviewRecord) -> Result<ReviewInputs> {
        let inputs = self.capture(job).await?;
        ensure!(
            job.input_digest.as_deref() == Some(inputs.digest.hex().as_str()),
            "REVIEW_INPUT_CHANGED"
        );
        Ok(inputs)
    }
}
