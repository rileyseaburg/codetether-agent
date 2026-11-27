//! Richer reuse requires signed structured observations, never a legacy report alone.
use crate::{
    ArtifactStore, FreshReason as R, ReceiptBundle, Reproducibility, ReuseDecision, ReusePolicy,
    ReuseRequest, TrustAnchor,
};
impl ReceiptBundle {
    /// Independently recheck signature, current inputs and structured observations.
    /// # Arguments
    /// Expectations, trust and policy must come from the owner, not this bundle.
    /// # Returns
    /// Evidence applicability only, retaining its actual proof category. Whole-task
    /// requirements and cross-component coverage still require independent review.
    /// # Errors
    /// Invalid evidence yields `FreshRequired`; it never implies a passing verdict.
    /// # Examples
    /// Match `bundle.validate(&expected, &trust, &store, &policy)`; even
    /// `Reusable` is evidence for a reviewer, not authorization to finish a task.
    pub fn validate(
        &self,
        expected: &ReuseRequest<'_>,
        trust: &TrustAnchor,
        store: &ArtifactStore,
        policy: &ReusePolicy,
    ) -> ReuseDecision {
        let base = crate::validate_reuse(&self.receipt, expected, trust, store, policy);
        if matches!(base, ReuseDecision::FreshRequired(_)) {
            return base;
        }
        let claims = &self.receipt.claims;
        if !claims.artifacts.contains(&self.observation) {
            return ReuseDecision::FreshRequired(R::ObservationInvalid);
        }
        let Ok(observation) = self.read_observation(store) else {
            return ReuseDecision::FreshRequired(R::ObservationInvalid);
        };
        if observation.check(claims).is_err()
            || observation.required_level != expected.required_level
            || observation
                .output_ids()
                .any(|id| !claims.artifacts.contains(&id))
        {
            return ReuseDecision::FreshRequired(R::ObservationInvalid);
        }
        if observation.reproducibility != Reproducibility::Deterministic {
            return ReuseDecision::FreshRequired(R::FreshExecutionRequired);
        }
        base
    }
}

// No issuance, trust promotion, state mutation or artifact deletion on this path.
