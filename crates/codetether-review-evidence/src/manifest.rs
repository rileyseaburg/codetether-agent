//! Explicit workspace dependencies, including selected dirty and untracked files.
use crate::{Digest, Result};
use serde::{Deserialize, Serialize};
use std::{collections::BTreeMap, path::PathBuf};
/// The reviewer's knowledge of the complete dependency closure.
/// # Examples
/// ```
/// use codetether_review_evidence::DependencyKnowledge;
/// assert_ne!(DependencyKnowledge::Unknown, DependencyKnowledge::Complete);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum DependencyKnowledge {
    /// All inputs are explicitly selected; this is an authority assertion, not discovery.
    Complete,
    /// Missing or dynamic inputs forbid reuse.
    Unknown,
}
/// Bytes and canonical target bound to one normalized selected path.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FileEvidence {
    /// Workspace-relative resolved target, including symlink resolution.
    pub resolved: PathBuf,
    /// SHA-256 of the file contents.
    pub content: Digest,
}
/// A capability-scoped snapshot; constructing one does not infer dependency completeness.
/// # Examples
/// ```no_run
/// use codetether_review_evidence::{Manifest, DependencyKnowledge};
/// let manifest = Manifest::capture(std::path::Path::new("."), &["Cargo.toml".into()], DependencyKnowledge::Complete)?;
/// assert_eq!(manifest.files().len(), 1);
/// # Ok::<(), codetether_review_evidence::Error>(())
/// ```
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Manifest {
    pub(crate) root: PathBuf,
    pub(crate) files: BTreeMap<PathBuf, FileEvidence>,
    pub(crate) knowledge: DependencyKnowledge,
}
impl Manifest {
    /// Borrow the normalized selected paths and captured evidence.
    pub fn files(&self) -> &BTreeMap<PathBuf, FileEvidence> {
        &self.files
    }
    /// Return the declared dependency-closure knowledge.
    pub fn knowledge(&self) -> DependencyKnowledge {
        self.knowledge
    }
    /// Digest all paths, targets, bytes, root identity and closure knowledge.
    /// # Errors
    /// Returns encoding errors for nonrepresentable paths.
    pub fn digest(&self) -> Result<Digest> {
        Digest::record("manifest-v1", self)
    }
    /// Re-capture selected inputs to detect stale contents and symlink targets.
    /// # Errors
    /// Returns selection, I/O or encoding errors, never treating unreadable files as unchanged.
    pub fn unchanged(&self) -> Result<bool> {
        Ok(*self
            == Self::capture(
                &self.root,
                &self.files.keys().cloned().collect::<Vec<_>>(),
                self.knowledge,
            )?)
    }
}
