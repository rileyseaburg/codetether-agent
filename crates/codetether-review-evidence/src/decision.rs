//! Fail-closed reuse outcomes; invalid evidence is not a passing verdict.
use crate::ProofLevel;
/// Why another independent observation is required.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FreshReason {
    /// Signature, issuer or claim structure failed verification.
    Unauthenticated,
    /// Receipt belongs to another namespace or verification execution.
    WrongContext,
    /// Original requirement identity/text does not match.
    WrongRequirement,
    /// Source, environment, toolchain or policy binding changed.
    BindingChanged,
    /// Not all dependencies are known.
    UnknownDependencies,
    /// Files changed or cannot be safely read again.
    SourceChanged,
    /// Observation was failed or partial.
    NotPassing,
    /// Receipt is expired, future-dated or malformed in time.
    InvalidTime,
    /// Observed category is not accepted for the required category.
    ProofMismatch,
    /// External observations require explicit, bounded freshness policy.
    ExternalFreshness,
    /// At least one signed result artifact is missing or corrupt.
    ArtifactUnavailable,
    /// Signed structured observations are absent, malformed or inconsistent.
    ObservationInvalid,
    /// This execution declares time/order/randomness-sensitive dependencies.
    FreshExecutionRequired,
}
/// Decision retains the actual category even under explicit substitution policy.
/// # Examples
/// ```
/// use codetether_review_evidence::{ReuseDecision, FreshReason};
/// assert!(matches!(ReuseDecision::FreshRequired(FreshReason::UnknownDependencies), ReuseDecision::FreshRequired(_)));
/// ```
#[must_use]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ReuseDecision {
    /// All dependencies, authenticity and freshness checks succeeded.
    Reusable {
        /// Actual observed category, never upgraded by reuse.
        observed_level: ProofLevel,
    },
    /// Re-execution or investigation is needed; this is not task completion.
    FreshRequired(FreshReason),
}
