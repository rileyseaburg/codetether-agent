//! Signed observations, distinct from a worker's unsupported completion claim.
use crate::{Digest, Fingerprint, ProofLevel, Verdict};
use serde::{Deserialize, Serialize};

/// Public identity of an independent signing authority.
/// The coordinator configures trust in this identity and key out of band.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Issuer {
    /// Named independent reviewer or service.
    pub authority: String,
    /// Administrative trust boundary; not derived from worker input.
    pub trust_domain: String,
}
/// Complete observation signed by an independent reviewer.
/// See the crate-level example for construction and issuance.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ReceiptClaims {
    /// Stable identifier of the original requirement.
    pub requirement_id: String,
    /// Digest of the original required text.
    pub required_text_digest: Digest,
    /// All source and environment input identities.
    pub binding: Fingerprint,
    /// Authenticated tenant/session namespace.
    pub namespace: String,
    /// Independently assigned execution identity.
    pub execution_id: String,
    /// Unix seconds at issuance.
    pub issued_at: u64,
    /// Exclusive Unix expiry; required even for local proof.
    pub expires_at: u64,
    /// Observation outcome, never a worker-supplied approval flag.
    pub verdict: Verdict,
    /// Actual evidence category; has no ordinal ordering.
    pub proof_level: ProofLevel,
    /// Immutable result-artifact identities, verified before reuse.
    pub artifacts: Vec<Digest>,
}
/// Serializable Ed25519 attestation; modifying public fields invalidates its signature.
/// Verify only against a coordinator-configured [`crate::TrustAnchor`].
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Receipt {
    /// The independently observed requirement and evidence.
    pub claims: ReceiptClaims,
    /// Authority identity bound by the signature.
    pub issuer: Issuer,
    pub(crate) signature: Vec<u8>,
}
