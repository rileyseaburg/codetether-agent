//! Owner-declared selection; never deserialize this capability from model input.
use crate::{DependencyKnowledge, Error, Result};
use std::path::PathBuf;

/// Explicit authorized files and nonsecret execution identities.
///
/// The owner must exclude credentials and declare the entire dependency closure.
/// Known credential/control paths are also refused, but this is not a content
/// scanner. Re-evaluate selection after dependency changes; unselected files
/// are not discovered. Limits: 4096 files, 16 MiB/file, 64 MiB total.
/// # Examples
/// ```text
/// SnapshotSelection {
///     paths: authorized_files,
///     knowledge: DependencyKnowledge::Complete,
///     environment: "dev-image-digest".into(),
///     toolchain: "rust-toolchain-digest".into(),
///     policy: "task-review-v2".into(),
/// }
/// ```
#[derive(Clone, Debug)]
pub struct SnapshotSelection {
    /// Source-relative regular files, including relevant dirty/untracked inputs.
    pub paths: Vec<PathBuf>,
    /// Trusted declaration; unknown closure is refused, not guessed.
    pub knowledge: DependencyKnowledge,
    /// Nonsecret image/configuration identity, not raw environment variables.
    pub environment: String,
    /// Compiler/runtime/toolchain identity.
    pub toolchain: String,
    /// Independently selected verifier/invalidation policy identity.
    pub policy: String,
}
impl SnapshotSelection {
    pub(super) fn validate(&self) -> Result<()> {
        if self.knowledge != DependencyKnowledge::Complete
            || self.paths.is_empty()
            || self.paths.len() > 4096
            || [&self.environment, &self.toolchain, &self.policy]
                .iter()
                .any(|value| value.trim().is_empty() || value.len() > 1024)
        {
            return Err(Error::InvalidInput);
        }
        Ok(())
    }
}
