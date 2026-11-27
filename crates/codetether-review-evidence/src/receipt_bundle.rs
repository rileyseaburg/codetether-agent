//! Immutable receipt envelopes referencing a separately hashed execution record.
use crate::{ArtifactStore, Digest, ExecutionObservation, Receipt, Result};
use serde::{Deserialize, Serialize};
#[derive(Clone, Debug, Serialize, Deserialize)]
enum Version {
    #[serde(rename = "review-receipt-bundle-v1")]
    V1,
}

/// A signed receipt plus its signed, content-addressed observation reference.
/// # Examples
/// Open with `ReceiptBundle::open(&store, id)?`, then call `validate` against
/// owner-supplied expectations. Opening alone does not establish authenticity.
#[derive(Clone, Debug, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct ReceiptBundle {
    version: Version,
    pub(crate) receipt: Receipt,
    pub(crate) observation: Digest,
}
impl ReceiptBundle {
    pub(crate) fn new(receipt: Receipt, observation: Digest) -> Self {
        Self {
            version: Version::V1,
            receipt,
            observation,
        }
    }
    /// Open an immutable bundle, without trusting its signature or applicability.
    /// # Errors
    /// Rejects missing/corrupt bytes, unknown versions and malformed structures.
    pub fn open(store: &ArtifactStore, id: Digest) -> Result<Self> {
        Ok(serde_json::from_slice(&store.read_bounded(id, 1_048_576)?)?)
    }
    /// Inspect untrusted claims; use `validate` before relying on them.
    pub fn receipt(&self) -> &Receipt {
        &self.receipt
    }
    /// Read the bounded, content-addressed observation without granting trust.
    /// # Arguments
    /// `store` must be the owner's authorized artifact store.
    /// # Returns
    /// The original observation. Call `validate` before relying on its contents.
    /// # Errors
    /// Rejects missing, corrupt, oversized or malformed observation bytes.
    /// # Examples
    /// Use `bundle.read_observation(&store)?` only after checking `bundle.validate`.
    pub fn read_observation(&self, store: &ArtifactStore) -> Result<ExecutionObservation> {
        Ok(serde_json::from_slice(
            &store.read_bounded(self.observation, 262_144)?,
        )?)
    }
}
