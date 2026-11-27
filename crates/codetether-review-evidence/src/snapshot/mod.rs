//! Retained copies of explicitly authorized review inputs, not Git checkouts.
//!
//! Owners supply a complete nonsecret selection to [`Snapshot::capture`].
//! No dependency discovery, deletion, or review activation occurs. The initial
//! implementation requires Unix no-follow operations; other platforms refuse.
mod capture;
mod descriptor;
mod files;
mod filesystem;
mod modes;
pub(crate) mod open_handle;
mod prepare;
mod publish;
mod selection;
mod selection_path;
mod store;
mod verify;
mod verify_descriptor;
mod verify_tree;
mod walk;
use crate::Digest;
pub use selection::SnapshotSelection;
use std::path::PathBuf;

/// A durably published snapshot; dropping the handle never deletes its files.
///
/// Read-only modes deter accidents, not a malicious owner/root. Verify before
/// use and re-capture live inputs before finalization. Capture is not a kernel
/// transaction against noncooperating external writers.
/// # Examples
/// ```text
/// let snapshot = Snapshot::capture(&authorized_workspace, &selection)?;
/// snapshot.verify()?;
/// run_verifier(snapshot.workspace());
/// ```
#[derive(Clone, Debug)]
pub struct Snapshot {
    root: PathBuf,
    workspace: PathBuf,
    digest: Digest,
}
impl Snapshot {
    /// Borrow the retained execution directory, not the live source directory.
    pub fn workspace(&self) -> &std::path::Path {
        &self.workspace
    }
    /// Return the binding over selected bytes, modes and runtime identities.
    pub fn digest(&self) -> Digest {
        self.digest
    }
}
