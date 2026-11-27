//! Cheap authenticated-claim checks before reopening source and artifact files.
use crate::{FreshReason as R, ReceiptClaims, ReusePolicy, ReuseRequest, Verdict};

pub(crate) fn check(
    c: &ReceiptClaims,
    expected: &ReuseRequest<'_>,
    policy: &ReusePolicy,
) -> Result<(), R> {
    if c.namespace != expected.namespace || c.execution_id != expected.execution_id {
        return Err(R::WrongContext);
    }
    if c.requirement_id != expected.requirement_id
        || c.required_text_digest != expected.required_text_digest
    {
        return Err(R::WrongRequirement);
    }
    if c.binding != *expected.binding
        || expected.binding.requirement != expected.required_text_digest
    {
        return Err(R::BindingChanged);
    }
    if c.verdict != Verdict::Pass {
        return Err(R::NotPassing);
    }
    if expected.now < c.issued_at || expected.now >= c.expires_at {
        return Err(R::InvalidTime);
    }
    if c.proof_level != expected.required_level
        && !policy
            .level_substitutions
            .contains(&(expected.required_level, c.proof_level))
    {
        return Err(R::ProofMismatch);
    }
    if (c.proof_level.external() || expected.required_level.external())
        && policy
            .external_max_age_secs
            .is_none_or(|age| expected.now - c.issued_at > age)
    {
        return Err(R::ExternalFreshness);
    }
    Ok(())
}
