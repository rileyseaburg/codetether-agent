//! Authenticated, dependency-complete reuse gate; never mutates task state.
use crate::{
    ArtifactStore, DependencyKnowledge, FreshReason, Receipt, ReuseDecision, ReusePolicy,
    ReuseRequest, TrustAnchor,
};

/// Revalidate a signed receipt against authoritative expectations and current bytes.
///
/// # Arguments
/// `receipt` is untrusted input; `expected`, `trust` and `policy` come from the
/// coordinator. `artifacts` contains independently recorded outputs.
/// # Returns
/// Reusable evidence at its actual level, or a reason fresh verification is required.
/// All missing/corrupt inputs fail closed. This is not a task-completion decision.
/// # Examples
/// See the crate-level example for a complete signing and validation round trip.
/// # Consistency
/// This checks bytes, not an atomic live-filesystem snapshot. The coordinator
/// must fence finalization against later mutations and retain the reviewed snapshot.
pub fn validate_reuse(
    receipt: &Receipt,
    expected: &ReuseRequest<'_>,
    trust: &TrustAnchor,
    artifacts: &ArtifactStore,
    policy: &ReusePolicy,
) -> ReuseDecision {
    match check(receipt, expected, trust, artifacts, policy) {
        Ok(()) => ReuseDecision::Reusable {
            observed_level: receipt.claims.proof_level,
        },
        Err(reason) => ReuseDecision::FreshRequired(reason),
    }
}
fn check(
    receipt: &Receipt,
    e: &ReuseRequest<'_>,
    trust: &TrustAnchor,
    store: &ArtifactStore,
    policy: &ReusePolicy,
) -> Result<(), FreshReason> {
    use FreshReason as R;
    trust.verify(receipt).map_err(|_| R::Unauthenticated)?;
    crate::eligibility::check(&receipt.claims, e, policy)?;
    if e.manifest.knowledge() != DependencyKnowledge::Complete {
        return Err(R::UnknownDependencies);
    }
    if e.manifest.digest().ok() != Some(e.binding.manifest) {
        return Err(R::BindingChanged);
    }
    if !e.manifest.unchanged().map_err(|_| R::SourceChanged)? {
        return Err(R::SourceChanged);
    }
    for id in &receipt.claims.artifacts {
        store.verify(*id).map_err(|_| R::ArtifactUnavailable)?;
    }
    Ok(())
}
