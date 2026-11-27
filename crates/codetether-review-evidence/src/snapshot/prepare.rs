//! Capture explicit owner selections; Git tracking status is irrelevant.
use super::{
    SnapshotSelection,
    descriptor::{Captured, Descriptor},
    files, selection_path,
};
use crate::{Error, Result};
use cap_std::fs::Dir;
use std::{collections::BTreeMap, path::Path};

pub(super) fn capture(root: &Path, dir: &Dir, selection: &SnapshotSelection) -> Result<Captured> {
    selection.validate()?;
    let mut descriptor = Descriptor {
        version: 1,
        source: root.to_owned(),
        environment: selection.environment.clone(),
        toolchain: selection.toolchain.clone(),
        policy: selection.policy.clone(),
        files: BTreeMap::new(),
    };
    let mut bytes = BTreeMap::new();
    let mut total = 0_usize;
    for path in &selection.paths {
        let name = selection_path::normalize(root, path)?;
        if descriptor.files.contains_key(&name) {
            return Err(Error::InvalidInput);
        }
        let (entry, content) = files::read(dir, &name)?;
        total = total
            .checked_add(content.len())
            .ok_or(Error::InvalidInput)?;
        if total > files::MAX_TOTAL {
            return Err(Error::InvalidInput);
        }
        descriptor.files.insert(name.clone(), entry);
        bytes.insert(name, content);
    }
    Ok(Captured { descriptor, bytes })
}
