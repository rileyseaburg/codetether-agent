//! Reopen retained snapshots only after manifest and exact-content validation.
use super::{Snapshot, filesystem, store, verify_descriptor, verify_tree};
use crate::{Digest, Error, Result};
use std::path::Path;

impl Snapshot {
    /// Reopen an existing snapshot without creating or repairing any files.
    /// # Arguments
    /// `source` is the trusted original workspace; `digest` is its saved binding.
    /// # Returns
    /// A snapshot whose manifest, files and modes match that binding.
    /// # Errors
    /// Returns an error for missing, partial, altered, or unsupported storage.
    /// # Examples
    /// See [`Snapshot`] for verification before execution.
    pub fn open(source: &Path, digest: Digest) -> Result<Self> {
        let root = source.canonicalize()?;
        let workspace = store::path(&root, &digest.hex());
        let result = Self {
            root,
            workspace,
            digest,
        };
        result.verify()?;
        Ok(result)
    }

    /// Recheck retained bytes and modes; never repair or remove contrary evidence.
    /// # Returns
    /// Unit only when the saved manifest and exact directory contents match.
    /// # Errors
    /// Refuses missing/corrupt files, links, extras, changed modes and moved roots.
    pub fn verify(&self) -> Result<()> {
        let id = self.digest.hex();
        if self.root.canonicalize()? != self.root || self.workspace != store::path(&self.root, &id)
        {
            return Err(Error::Integrity);
        }
        let store = store::open(&self.root, false)?;
        store::registered(&store, &id)?;
        let destination = filesystem::child(&store, Path::new(&id), false)?;
        let descriptor = verify_descriptor::read(&destination, &self.root, self.digest)?;
        verify_tree::verify(
            &filesystem::child(&destination, Path::new("files"), false)?,
            &descriptor.files,
        )
    }
}
