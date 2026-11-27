//! Explicit-selection input source backed by retained managed snapshots.
use crate::{InputSource, ReviewInputs};
use anyhow::{Result, ensure};
use async_trait::async_trait;
use codetether_goal_core::review::ReviewRecord;
use codetether_review_evidence::{Snapshot, SnapshotSelection};
use std::path::PathBuf;

/// Capture owner-authorized files, never files selected by tool JSON.
///
/// This source re-captures current inputs at each coordinator fence. Unchanged
/// inputs reuse an integrity-checked snapshot; changed inputs produce a different
/// digest. Owners must replace the selection when its dependency closure changes.
/// This does not discover dependencies, enable reviews, or authorize receipt reuse.
/// # Examples
/// ```text
/// let source = ManagedInputs::new(canonical_workspace, authorized_selection)?;
/// let inputs = BoundInputs::new(workspace, policy, Arc::new(source))?;
/// ```
pub struct ManagedInputs {
    workspace: PathBuf,
    selection: SnapshotSelection,
}
impl ManagedInputs {
    /// Bind an explicit source selection without capturing or admitting work.
    /// # Arguments
    /// `workspace` is the trusted source root; `selection` includes its policy.
    /// # Returns
    /// An input source retaining the canonical workspace and owner selection.
    /// # Errors
    /// Refuses a missing/non-directory workspace. Capture validates the selection.
    pub fn new(workspace: PathBuf, selection: SnapshotSelection) -> Result<Self> {
        let workspace = workspace.canonicalize()?;
        ensure!(workspace.is_dir(), "REVIEW_WORKSPACE_NOT_DIRECTORY");
        Ok(Self {
            workspace,
            selection,
        })
    }
}
#[async_trait]
impl InputSource for ManagedInputs {
    async fn capture(&self, job: &ReviewRecord) -> Result<ReviewInputs> {
        ensure!(
            std::path::Path::new(&job.request.workspace) == self.workspace,
            "REVIEW_WORKSPACE_MISMATCH"
        );
        ensure!(
            job.request.policy == self.selection.policy,
            "REVIEW_POLICY_MISMATCH"
        );
        let workspace = self.workspace.clone();
        let selection = self.selection.clone();
        // Blocking filesystem work cannot hold a Tokio worker or journal lock.
        // Cancellation may leave a retained artifact, never a completion verdict.
        let snapshot =
            tokio::task::spawn_blocking(move || Snapshot::capture(&workspace, &selection))
                .await??;
        Ok(ReviewInputs {
            workspace: snapshot.workspace().to_owned(),
            digest: snapshot.digest(),
        })
    }
}
