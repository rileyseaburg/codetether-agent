//! Independent native verification of owner-bound immutable review inputs.
use codetether_review_coordinator::BoundInputs;
use std::marker::PhantomData;

/// Coordinator runner using the application's independent verifier factory.
///
/// Construction neither starts work nor enables a session's review capability.
/// The owner must retain this runner and its input source beyond a tool call.
/// Native execution requires the matching inherited session control handle.
/// # Examples
/// ```text
/// let runner = ReviewRunner::<ApplicationVerifier>::new(inputs, worker_model, control);
/// let owner = Coordinator::new(Arc::new(runner), limits);
/// // Install authority only after runtime capability negotiation.
/// ```
pub struct ReviewRunner<F> {
    pub(super) inputs: BoundInputs,
    pub(super) worker_model: Option<String>,
    pub(super) control: codetether_session_control::ControlHandle,
    marker: PhantomData<fn() -> F>,
}

impl<F: crate::VerifierFactory + 'static> ReviewRunner<F> {
    /// Construct an inactive runner from trusted runtime configuration.
    /// # Arguments
    /// * `inputs` — Owner-bound immutable snapshot authority.
    /// * `worker_model` — Actual worker routing used to select an independent reviewer.
    /// * `control` — Trusted owning execution; matching only a session ID is insufficient.
    /// # Returns
    /// A runner that refuses execution without matching inputs and session control.
    /// # Examples
    /// ```text
    /// let runner = ReviewRunner::<ApplicationVerifier>::new(bound_inputs, model, control);
    /// ```
    pub fn new(
        inputs: BoundInputs,
        worker_model: Option<String>,
        control: codetether_session_control::ControlHandle,
    ) -> Self {
        Self {
            inputs,
            worker_model,
            control,
            marker: PhantomData,
        }
    }
}
