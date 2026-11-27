//! Signing material belongs only to an independent authority, never to a worker.
use crate::{Error, Issuer, Receipt, ReceiptClaims, Result, TrustAnchor};
use ring::signature::{Ed25519KeyPair, KeyPair};

/// Independent issuer of review attestations; deliberately does not implement Debug.
/// # Examples
/// ```
/// use codetether_review_evidence::{Issuer, SigningAuthority};
/// // Example seed only; production keys come from a protected signing service.
/// let issuer = Issuer { authority: "reviewer".into(), trust_domain: "test".into() };
/// let signer = SigningAuthority::from_seed(issuer, &[7; 32]).unwrap();
/// assert_eq!(signer.trust_anchor().issuer.authority, "reviewer");
/// ```
pub struct SigningAuthority {
    key: Ed25519KeyPair,
    issuer: Issuer,
}
impl SigningAuthority {
    /// Load a protected Ed25519 seed without environment lookup.
    /// # Errors
    /// Returns invalid-input errors for blank identities or invalid key material.
    pub fn from_seed(issuer: Issuer, seed: &[u8; 32]) -> Result<Self> {
        if issuer.authority.trim().is_empty() || issuer.trust_domain.trim().is_empty() {
            return Err(Error::InvalidInput);
        }
        let key = Ed25519KeyPair::from_seed_unchecked(seed).map_err(|_| Error::InvalidInput)?;
        Ok(Self { key, issuer })
    }
    /// Export public trust material for out-of-band coordinator configuration.
    pub fn trust_anchor(&self) -> TrustAnchor {
        TrustAnchor {
            issuer: self.issuer.clone(),
            public_key: self.key.public_key().as_ref().to_vec(),
        }
    }
    /// Sign the independently observed claims; callers must not forward unchecked worker claims.
    /// # Errors
    /// Rejects incomplete claims and mismatched requirement bindings.
    pub fn issue(&self, claims: ReceiptClaims) -> Result<Receipt> {
        claims.validate()?;
        let mut receipt = Receipt {
            claims,
            issuer: self.issuer.clone(),
            signature: Vec::new(),
        };
        receipt.signature = self.key.sign(&receipt.signing_bytes()?).as_ref().to_vec();
        Ok(receipt)
    }
}
