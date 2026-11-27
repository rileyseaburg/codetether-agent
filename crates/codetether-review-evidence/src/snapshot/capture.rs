//! Capture, publish, and recheck source before returning execution authority.
use super::{Snapshot, SnapshotSelection, prepare, publish};
use crate::{Error, Result};
use cap_std::{ambient_authority, fs::Dir};
use std::path::Path;

impl Snapshot {
    /// Capture explicitly authorized files into managed, read-only storage.
    /// # Arguments
    /// `source` is the trusted workspace; `selection` declares authorized files
    /// and the complete dependency/environment/toolchain/policy binding.
    /// # Returns
    /// A retained snapshot after source and stored-byte integrity checks.
    /// # Errors
    /// Refuses unknown closure, size violations, unsupported platforms,
    /// symlinks/special files, unsafe paths, changed inputs, and partial/corrupt
    /// previous publications. Failed artifacts remain; none are repaired/deleted.
    /// # Examples
    /// See [`Snapshot`] for explicit capture and verification before execution.
    pub fn capture(source: &Path, selection: &SnapshotSelection) -> Result<Self> {
        selection.validate()?;
        let root = source.canonicalize()?;
        let dir = Dir::open_ambient_dir(&root, ambient_authority())?;
        let captured = prepare::capture(&root, &dir, selection)?;
        let digest = captured.descriptor.digest()?;
        let result = publish::publish(&root, &captured)?;
        drop(captured);
        if prepare::capture(&root, &dir, selection)?
            .descriptor
            .digest()?
            != digest
        {
            return Err(Error::Integrity);
        }
        result.verify()?;
        Ok(result)
    }
}
