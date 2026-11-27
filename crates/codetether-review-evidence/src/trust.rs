//! Public trust anchors and signature verification.
use crate::{Error, Issuer, Receipt, ReceiptClaims, Result};
use ring::signature::{ED25519, UnparsedPublicKey};
use serde::{Deserialize, Serialize};

/// Out-of-band trusted public key and authority identity.
/// Never construct this from fields in the receipt being checked.
/// See [`crate::SigningAuthority::trust_anchor`] for fixture construction.
#[derive(Clone, Debug, Serialize, Deserialize)]
pub struct TrustAnchor {
    /// Coordinator-selected authority and trust domain.
    pub issuer: Issuer,
    /// Ed25519 public key bytes (32 bytes).
    pub public_key: Vec<u8>,
}
impl TrustAnchor {
    /// Verify the issuer, signature and structural consistency of a receipt.
    /// # Errors
    /// Returns integrity/input errors for wrong authority, tampering or malformed claims.
    pub fn verify(&self, receipt: &Receipt) -> Result<()> {
        if self.issuer != receipt.issuer {
            return Err(Error::Integrity);
        }
        UnparsedPublicKey::new(&ED25519, &self.public_key)
            .verify(&receipt.signing_bytes()?, &receipt.signature)
            .map_err(|_| Error::Integrity)?;
        receipt.claims.validate()
    }
}
impl Receipt {
    pub(crate) fn signing_bytes(&self) -> Result<Vec<u8>> {
        Ok(serde_json::to_vec(&(
            "review-receipt-v1",
            &self.issuer,
            &self.claims,
        ))?)
    }
}
impl ReceiptClaims {
    pub(crate) fn validate(&self) -> Result<()> {
        let fields = [
            &self.requirement_id,
            &self.namespace,
            &self.execution_id,
            &self.binding.environment,
            &self.binding.toolchain,
            &self.binding.policy,
        ];
        if fields.iter().any(|s| s.trim().is_empty())
            || self.artifacts.is_empty()
            || self.issued_at >= self.expires_at
            || self.required_text_digest != self.binding.requirement
        {
            return Err(Error::InvalidInput);
        }
        Ok(())
    }
}
