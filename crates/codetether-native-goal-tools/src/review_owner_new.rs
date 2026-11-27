//! Compose native ownership without starting work or acquiring a new control lease.
use crate::{ReviewOptions, ReviewOwner, ReviewRunner, VerifierFactory, review_binding::Binding};
use anyhow::{Context, Result, ensure};
use codetether_review_coordinator::{BoundInputs, Coordinator};
use codetether_session_control::ControlHandle;
use codetether_session_task::{ReviewAuthority, ReviewContext};
use std::{
    sync::Arc,
    time::{SystemTime, UNIX_EPOCH},
};

impl ReviewOwner {
    /// Construct an inactive owner from the current authenticated execution.
    /// # Arguments
    /// `options` is trusted runtime configuration, not model-supplied metadata.
    /// # Returns
    /// An owner retaining the same control, coordinator and deadline across calls.
    /// # Errors
    /// Rejects missing/cancelled controls, expired deadlines, invalid input
    /// authority, and journals currently routed through the protected service.
    /// # Examples
    /// See [`ReviewOwner`] for construction and explicit invocation scoping.
    pub fn new<F: VerifierFactory + 'static>(options: ReviewOptions) -> Result<Self> {
        let control = ControlHandle::current().context("REVIEW_CONTROL_REQUIRED")?;
        ensure!(!control.is_cancelled(), "REVIEW_PARENT_CANCELLED");
        let session_id = control
            .session_id()
            .context("REVIEW_SESSION_REQUIRED")?
            .to_owned();
        let now = i64::try_from(SystemTime::now().duration_since(UNIX_EPOCH)?.as_millis())?;
        ensure!(options.deadline_ms > now, "REVIEW_DEADLINE_EXPIRED");
        let workspace = options.workspace.canonicalize()?;
        let inputs = BoundInputs::new(workspace.clone(), options.policy.clone(), options.inputs)?;
        let runner = ReviewRunner::<F>::new(inputs, options.worker_model, control);
        let context = ReviewContext {
            coordinator: Coordinator::new(Arc::new(runner), options.limits),
            session_id,
            workspace,
            policy: options.policy,
            deadline_ms: options.deadline_ms,
        };
        let binding = Binding::new(ReviewAuthority::Native(context.clone()))?;
        Ok(Self { context, binding })
    }
}
