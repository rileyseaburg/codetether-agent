//! Stable review bindings; callers supply nonsecret identities, never raw environments.
use crate::{Digest, Error, Manifest, Result};
use serde::{Deserialize, Serialize};
/// All inputs that must match before a review result can be reused.
/// # Examples
/// ```no_run
/// use codetether_review_evidence::{Fingerprint, Digest, Manifest, DependencyKnowledge};
/// let manifest = Manifest::capture(std::path::Path::new("."), &[], DependencyKnowledge::Complete)?;
/// let binding = Fingerprint::new(Digest::of(b"requirement"), &manifest, "env-v1", "rust-1.85", "policy-v1")?;
/// assert_eq!(binding.requirement, Digest::of(b"requirement"));
/// # Ok::<(), codetether_review_evidence::Error>(())
/// ```
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Fingerprint {
    /// Digest of original required text.
    pub requirement: Digest,
    /// Digest of the complete source/dependency manifest.
    pub manifest: Digest,
    /// Nonsecret execution environment identity or configuration revision.
    pub environment: String,
    /// Compiler/runtime/toolchain identity.
    pub toolchain: String,
    /// Reviewer/invalidation policy version.
    pub policy: String,
}
impl Fingerprint {
    /// Bind explicit inputs without reading process environment variables.
    /// # Errors
    /// Rejects empty identities or an unencodable manifest.
    pub fn new(
        requirement: Digest,
        manifest: &Manifest,
        environment: &str,
        toolchain: &str,
        policy: &str,
    ) -> Result<Self> {
        if [environment, toolchain, policy]
            .iter()
            .any(|s| s.trim().is_empty())
        {
            return Err(Error::InvalidInput);
        }
        Ok(Self {
            requirement,
            manifest: manifest.digest()?,
            environment: environment.into(),
            toolchain: toolchain.into(),
            policy: policy.into(),
        })
    }
    /// Return the domain-separated digest over all binding fields.
    /// # Errors
    /// Returns an encoding error if serialization fails.
    pub fn digest(&self) -> Result<Digest> {
        Digest::record("review-binding-v1", self)
    }
}
