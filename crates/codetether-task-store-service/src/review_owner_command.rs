//! Opt-in construction from service configuration, never from wire parameters.
use crate::{ReviewOwner, command_runner::CommandRunner, review::CommandReviewer};
use anyhow::{Result, ensure};
use codetether_review_coordinator::{BoundInputs, InputSource, Limits};
use std::sync::Arc;

impl ReviewOwner {
    /// Create an unattached owner using the confined independent helper.
    ///
    /// # Arguments
    /// * `reviewer` — Administrator-selected executable, workspace and private store.
    /// * `policy` — Fixed policy identity included in every review binding.
    /// * `source` — Trusted immutable snapshot and dependency-closure authority.
    /// * `limits` — Operator-selected capacities, not submission overrides.
    /// # Returns
    /// An owner that needs `with_controls` before `Store::with_review_owner`.
    /// Parent execution authority is mandatory; a timer alone is insufficient.
    /// The default service startup does not call this constructor.
    /// # Errors
    /// Rejects inaccessible configuration, invalid policy, or runtime startup failure.
    /// # Examples
    /// ```text
    /// let owner = ReviewOwner::with_command(reviewer, policy, source, limits)?;
    /// let store = store.with_review_owner(owner.with_controls(control_source)?)?;
    /// // Recover durable jobs before accepting new requests.
    /// ```
    pub fn with_command(
        mut reviewer: CommandReviewer,
        policy: String,
        source: Arc<dyn InputSource>,
        limits: Limits,
    ) -> Result<Self> {
        reviewer.workspace = reviewer.workspace.canonicalize()?;
        reviewer.executable = reviewer.executable.canonicalize()?;
        reviewer.store = reviewer.store.canonicalize()?;
        ensure!(
            reviewer.executable.is_file() && reviewer.store.is_dir(),
            "REVIEW_CONFIGURATION_INVALID"
        );
        ensure!(
            !reviewer.workspace.starts_with(&reviewer.store)
                && !reviewer.store.starts_with(&reviewer.workspace),
            "REVIEW_PRIVATE_STORE_OVERLAPS_WORKSPACE"
        );
        let workspace = reviewer.workspace.clone();
        let inputs = BoundInputs::new(workspace.clone(), policy.clone(), source)?;
        Self::new(
            Arc::new(CommandRunner { inputs, reviewer }),
            limits,
            workspace,
            policy,
        )
    }
}
