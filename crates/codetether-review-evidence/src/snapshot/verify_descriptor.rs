//! Authenticate manifest bytes against the runtime-held snapshot identity.
use super::{SnapshotSelection, descriptor::Descriptor, files, modes, selection_path};
use crate::{DependencyKnowledge, Digest, Error, Result};
use cap_std::fs::Dir;
use std::{collections::BTreeSet, ffi::OsString, path::Path};

pub(super) fn read(dir: &Dir, root: &Path, digest: Digest) -> Result<Descriptor> {
    modes::readonly(dir)?;
    let mut names: BTreeSet<OsString> = ["files", "descriptor.json", "ready"]
        .into_iter()
        .map(OsString::from)
        .collect();
    for entry in dir.entries()? {
        if !names.remove(&entry?.file_name()) {
            return Err(Error::Integrity);
        }
    }
    if !names.is_empty() {
        return Err(Error::Integrity);
    }
    let (ready_mode, ready) = files::read(dir, Path::new("ready"))?;
    let (manifest_mode, bytes) = files::read(dir, Path::new("descriptor.json"))?;
    if ready_mode.mode != 0o444 || manifest_mode.mode != 0o444 || ready != digest.hex().as_bytes() {
        return Err(Error::Integrity);
    }
    let descriptor: Descriptor = serde_json::from_slice(&bytes)?;
    if descriptor.version != 1 || descriptor.source != root || descriptor.digest()? != digest {
        return Err(Error::Integrity);
    }
    SnapshotSelection {
        paths: descriptor.files.keys().cloned().collect(),
        knowledge: DependencyKnowledge::Complete,
        environment: descriptor.environment.clone(),
        toolchain: descriptor.toolchain.clone(),
        policy: descriptor.policy.clone(),
    }
    .validate()?;
    for (path, entry) in &descriptor.files {
        if selection_path::normalize(root, path)? != *path || entry.mode & !0o777 != 0 {
            return Err(Error::Integrity);
        }
    }
    Ok(descriptor)
}
