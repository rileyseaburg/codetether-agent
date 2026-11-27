//! Service-owned review execution; never constructed from a wire request.
use anyhow::{Result, ensure};
use codetether_review_coordinator::{Coordinator, Limits, Runner};
use std::{path::PathBuf, sync::Arc};
use tokio::runtime::{Builder, Runtime};

/// Administrator-bound coordinator whose lifetime outlasts socket connections.
/// The supplied runner must enforce service confinement and execution policy.
/// Construction alone does not enable a server or advertise v2 support.
/// # Examples
/// Attach one owner to a store during trusted service initialization, not while
/// handling a client request. The default store has no review owner.
pub struct ReviewOwner {
    pub(super) runtime: Option<Runtime>,
    pub(super) coordinator: Coordinator,
    pub(super) admission: tokio::sync::Mutex<()>,
    pub(super) controls: Option<Arc<dyn crate::ReviewControlSource>>,
    pub(super) workspace: PathBuf,
    pub(super) policy: String,
}
impl ReviewOwner {
    /// Create a bounded, service-owned runtime with fixed workspace and policy.
    /// # Arguments
    /// All inputs must originate from trusted service configuration. `runner`
    /// owns independent verification; `limits` cannot be changed by callers.
    /// # Returns
    /// An unattached owner. Submitted jobs have a maximum 120-second lifetime.
    /// # Errors
    /// Returns invalid configuration, canonicalization or runtime startup errors.
    /// # Examples
    /// Supply the same canonical workspace and policy enforced by the runner.
    pub fn new(
        runner: Arc<dyn Runner>,
        limits: Limits,
        workspace: PathBuf,
        policy: String,
    ) -> Result<Self> {
        ensure!(
            !policy.trim().is_empty() && policy.len() <= 1024,
            "invalid review policy"
        );
        let workspace = workspace.canonicalize()?;
        ensure!(workspace.is_dir(), "review workspace must be a directory");
        let runtime = Builder::new_multi_thread()
            .worker_threads(2)
            .enable_all()
            .build()?;
        let coordinator = {
            let _scope = runtime.enter();
            Coordinator::new(runner, limits)
        };
        Ok(Self {
            runtime: Some(runtime),
            coordinator,
            workspace,
            policy,
            admission: tokio::sync::Mutex::new(()),
            controls: None,
        })
    }
}
impl Drop for ReviewOwner {
    fn drop(&mut self) {
        if let Some(runtime) = self.runtime.take() {
            runtime.shutdown_background();
        }
    }
}
