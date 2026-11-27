//! Capability-scoped, hash-addressed artifact access.
use crate::{Digest, Error, Result};
use cap_std::{ambient_authority, fs::Dir};
use std::{io::Read, path::Path};

/// Immutable-by-API artifact storage; tampering is detected on every read.
/// # Examples
/// ```no_run
/// use codetether_review_evidence::ArtifactStore;
/// let store = ArtifactStore::open(std::path::Path::new("artifacts"))?;
/// let id = store.put(b"report")?;
/// assert_eq!(store.read(id)?, b"report");
/// # Ok::<(), codetether_review_evidence::Error>(())
/// ```
pub struct ArtifactStore {
    pub(crate) dir: Dir,
}
impl ArtifactStore {
    /// Open or create the caller-authorized artifact directory.
    /// # Errors
    /// Returns filesystem errors; this does not change directory permissions.
    pub fn open(root: &Path) -> Result<Self> {
        std::fs::create_dir_all(root)?;
        Ok(Self {
            dir: Dir::open_ambient_dir(root, ambient_authority())?,
        })
    }
    /// Read an ordinary artifact file and verify its content-address.
    /// # Arguments
    /// `id` is the expected SHA-256 digest, not an arbitrary path.
    /// # Returns
    /// Exact bytes only when their digest matches.
    /// # Errors
    /// Rejects missing objects, symlinks, non-files and digest mismatches.
    pub fn read(&self, id: Digest) -> Result<Vec<u8>> {
        self.read_bounded(id, u64::MAX)
    }
    pub(crate) fn read_bounded(&self, id: Digest, limit: u64) -> Result<Vec<u8>> {
        let file = crate::artifact_open::open(&self.dir, &id.hex())?;
        if file.metadata()?.len() > limit {
            return Err(Error::Integrity);
        }
        let mut bytes = Vec::new();
        file.take(limit.saturating_add(1)).read_to_end(&mut bytes)?;
        if bytes.len() as u64 > limit || Digest::of(&bytes) != id {
            return Err(Error::Integrity);
        }
        Ok(bytes)
    }
}
