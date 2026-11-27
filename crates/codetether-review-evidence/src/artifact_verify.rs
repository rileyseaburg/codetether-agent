//! Constant-buffer integrity checking for artifacts whose bytes are not needed.
use crate::{ArtifactStore, Digest, Error, Result};
use std::io::Read;

impl ArtifactStore {
    /// Verify an artifact without allocating a buffer proportional to its size.
    /// # Arguments
    /// `id` is the expected content address in this authorized store.
    /// # Returns
    /// Unit only when the opened regular file matches its expected hash.
    /// # Errors
    /// Rejects unsafe/missing objects, read failures, content or length changes.
    /// # Examples
    /// Use `store.verify(id)?` when checking retained output integrity without
    /// loading its contents into a model context or a caller-owned byte buffer.
    pub fn verify(&self, id: Digest) -> Result<()> {
        let mut file = crate::artifact_open::open(&self.dir, &id.hex())?;
        let length = file.metadata()?.len();
        let observed = Digest::reader((&mut file).take(length.saturating_add(1)))?;
        if observed != id || file.metadata()?.len() != length {
            return Err(Error::Integrity);
        }
        Ok(())
    }
}

// The length-bounded reader cannot follow a concurrently growing file forever.
// Hashing uses a fixed 16 KiB buffer. This establishes byte integrity, not an
// execution result, proof category, trusted issuer or task-completion authority.

