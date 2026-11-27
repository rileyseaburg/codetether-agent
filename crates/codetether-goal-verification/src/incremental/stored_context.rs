//! Owner-selected identities for a single receipt-aware review invocation.
use codetether_review_evidence::{Digest, Manifest};

/// Current independent review inputs, never reconstructed from receipt claims.
/// # Examples
/// Supply this context to `StoredReceipts::new`, then `PreparedReview::new`.
/// Build a new context for every invocation; the coordinator must still fence
/// finalization against changes to the source, environment and policy.
#[derive(Clone)]
pub struct ReceiptContext {
    /// Complete owner-authorized source/dependency selection for this invocation.
    pub manifest: Manifest,
    /// Current nonsecret execution-environment identity.
    pub environment: String,
    /// Current compiler/runtime identity.
    pub toolchain: String,
    /// Current independent-review policy version.
    pub policy: String,
    /// Authenticated receipt namespace, not a model-provided session name.
    pub namespace: String,
}

/// One owner-retained receipt reference for an original requirement.
/// # Examples
/// Insert under the original requirement ID in the map for `StoredReceipts::new`.
/// Neither identity may be learned by trusting an unverified bundle's claims.
#[derive(Clone)]
pub struct StoredReceipt {
    /// Content address retained when the independent issuer published the bundle.
    pub bundle: Digest,
    /// Original independent execution identity retained by the owner.
    pub execution_id: String,
}

// These types deliberately do not deserialize worker-supplied configuration.
