//! Capability-relative capture never opens paths outside the authorized root.
use crate::{DependencyKnowledge, Digest, Error, Manifest, Result, manifest::FileEvidence, paths};
use cap_std::{ambient_authority, fs::Dir};
use std::{
    collections::BTreeMap,
    io::Read,
    path::{Path, PathBuf},
};

impl Manifest {
    /// Hash explicitly authorized file paths, independently of Git tracking state.
    ///
    /// # Arguments
    /// `root` is the authorized directory; `paths` are relative or root-contained
    /// absolute paths; `knowledge` is the reviewer's closure declaration.
    /// # Returns
    /// A deterministic manifest of normalized names, resolved targets and bytes.
    /// # Errors
    /// Rejects parent traversal, escaping symlinks, non-files and unreadable inputs.
    /// # Examples
    /// ```no_run
    /// use codetether_review_evidence::{Manifest, DependencyKnowledge};
    /// let snapshot = Manifest::capture(std::path::Path::new("."), &["Cargo.lock".into()], DependencyKnowledge::Complete)?;
    /// assert!(snapshot.unchanged()?);
    /// # Ok::<(), codetether_review_evidence::Error>(())
    /// ```
    pub fn capture(root: &Path, paths: &[PathBuf], knowledge: DependencyKnowledge) -> Result<Self> {
        let root = root.canonicalize()?;
        let dir = Dir::open_ambient_dir(&root, ambient_authority())?;
        let mut files = BTreeMap::new();
        for path in paths {
            let name = paths::normalize(&root, path)?;
            let resolved = dir.canonicalize(&name)?;
            let mut file = dir.open(&resolved)?;
            if !file.metadata()?.is_file() {
                return Err(Error::InvalidInput);
            }
            let mut bytes = Vec::new();
            file.read_to_end(&mut bytes)?;
            if dir.canonicalize(&name)? != resolved {
                return Err(Error::Integrity);
            }
            files.insert(
                name,
                FileEvidence {
                    resolved,
                    content: Digest::of(&bytes),
                },
            );
        }
        Ok(Self {
            root,
            files,
            knowledge,
        })
    }
}
