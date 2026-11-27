//! SHA-256 content identities with domain-separated structured hashing.
use crate::Result;
use serde::{Deserialize, Serialize};
use sha2::{Digest as _, Sha256};

/// A SHA-256 identity, never a filename supplied by an untrusted caller.
/// # Examples
/// ```
/// use codetether_review_evidence::Digest;
/// assert_eq!(Digest::of(b"hello").hex().len(), 64);
/// ```
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Digest([u8; 32]);
impl Digest {
    /// Hash bytes without interpreting their contents.
    pub fn of(bytes: &[u8]) -> Self {
        Self(Sha256::digest(bytes).into())
    }
    /// Return lowercase hexadecimal suitable for a content-addressed filename.
    pub fn hex(self) -> String {
        self.0.iter().map(|byte| format!("{byte:02x}")).collect()
    }
    pub(crate) fn reader(mut reader: impl std::io::Read) -> Result<Self> {
        let mut digest = Sha256::new();
        let mut buffer = [0_u8; 16_384];
        loop {
            let count = match reader.read(&mut buffer) {
                Err(error) if error.kind() == std::io::ErrorKind::Interrupted => continue,
                result => result?,
            };
            if count == 0 {
                break;
            }
            digest.update(&buffer[..count]);
        }
        Ok(Self(digest.finalize().into()))
    }
    pub(crate) fn record(domain: &str, value: &impl Serialize) -> Result<Self> {
        Ok(Self::of(&serde_json::to_vec(&(domain, value))?))
    }
}
